//! HTTPS GET tối giản bằng WinHTTP (TLS của Windows, không kéo thư viện TLS vào binary).

use std::ffi::c_void;
use std::ptr::{null, null_mut};

use windows_sys::Win32::Networking::WinHttp::{
    INTERNET_DEFAULT_HTTPS_PORT, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_DISABLE_REDIRECTS,
    WINHTTP_FLAG_SECURE, WINHTTP_OPTION_DISABLE_FEATURE, WINHTTP_QUERY_FLAG_NUMBER,
    WINHTTP_QUERY_LOCATION, WINHTTP_QUERY_STATUS_CODE, WinHttpCloseHandle, WinHttpConnect,
    WinHttpOpen, WinHttpOpenRequest, WinHttpQueryDataAvailable, WinHttpQueryHeaders,
    WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest, WinHttpSetOption,
    WinHttpSetTimeouts,
};

use super::wide;

/// Giới hạn kích thước phản hồi (cua.exe ~400KB): chặn file lạ quá lớn.
const MAX_BODY: usize = 8 * 1024 * 1024;

pub struct Response {
    pub status: u32,
    pub location: Option<String>,
    pub body: Vec<u8>,
}

/// Handle WinHTTP tự đóng khi ra khỏi phạm vi.
struct Handle(*mut c_void);

impl Handle {
    fn new(h: *mut c_void, what: &str) -> Result<Handle, String> {
        if h.is_null() {
            Err(format!("WinHTTP: {what} thất bại (mã {})", last_error()))
        } else {
            Ok(Handle(h))
        }
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: handle WinHTTP hợp lệ, đóng đúng một lần.
        unsafe { WinHttpCloseHandle(self.0) };
    }
}

fn last_error() -> u32 {
    // SAFETY: không có tiền điều kiện.
    unsafe { windows_sys::Win32::Foundation::GetLastError() }
}

fn query_status(req: &Handle) -> Result<u32, String> {
    let mut status = 0u32;
    let mut len = size_of::<u32>() as u32;
    // SAFETY: bộ đệm là u32 cục bộ, độ dài truyền đúng.
    let ok = unsafe {
        WinHttpQueryHeaders(
            req.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            (&mut status as *mut u32).cast(),
            &mut len,
            null_mut(),
        )
    };
    if ok == 0 {
        return Err(format!(
            "WinHTTP: không đọc được mã trạng thái (mã {})",
            last_error()
        ));
    }
    Ok(status)
}

fn query_location(req: &Handle) -> Option<String> {
    let mut buf = [0u16; 1024];
    let mut len = (buf.len() * 2) as u32;
    // SAFETY: bộ đệm cục bộ đủ `len` byte.
    let ok = unsafe {
        WinHttpQueryHeaders(
            req.0,
            WINHTTP_QUERY_LOCATION,
            null(),
            buf.as_mut_ptr().cast(),
            &mut len,
            null_mut(),
        )
    };
    (ok != 0).then(|| String::from_utf16_lossy(&buf[..len as usize / 2]))
}

/// GET https://{host}{path}. `follow`: tự đi theo chuyển hướng (tải file); tắt để đọc
/// header Location (tìm tag của `releases/latest`).
pub fn get(host: &str, path: &str, follow: bool) -> Result<Response, String> {
    let (agent, host_w, path_w, verb) = (
        wide(concat!("cua/", env!("CARGO_PKG_VERSION"))),
        wide(host),
        wide(path),
        wide("GET"),
    );
    // SAFETY: mọi chuỗi kết thúc bằng 0 và sống tới hết hàm; handle được bọc trong `Handle`.
    unsafe {
        let session = Handle::new(
            WinHttpOpen(
                agent.as_ptr(),
                WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
                null(),
                null(),
                0,
            ),
            "mở phiên",
        )?;
        WinHttpSetTimeouts(session.0, 10_000, 10_000, 15_000, 30_000);
        let conn = Handle::new(
            WinHttpConnect(session.0, host_w.as_ptr(), INTERNET_DEFAULT_HTTPS_PORT, 0),
            "kết nối",
        )?;
        let req = Handle::new(
            WinHttpOpenRequest(
                conn.0,
                verb.as_ptr(),
                path_w.as_ptr(),
                null(),
                null(),
                null(),
                WINHTTP_FLAG_SECURE,
            ),
            "tạo yêu cầu",
        )?;
        if !follow {
            let opt = WINHTTP_DISABLE_REDIRECTS;
            WinHttpSetOption(
                req.0,
                WINHTTP_OPTION_DISABLE_FEATURE,
                (&opt as *const u32).cast(),
                size_of::<u32>() as u32,
            );
        }
        if WinHttpSendRequest(req.0, null(), 0, null(), 0, 0, 0) == 0
            || WinHttpReceiveResponse(req.0, null_mut()) == 0
        {
            return Err(format!(
                "không kết nối được {host} (mã {}). Kiểm tra mạng.",
                last_error()
            ));
        }
        let status = query_status(&req)?;
        let location = query_location(&req);
        let mut body = Vec::new();
        loop {
            let mut avail = 0u32;
            if WinHttpQueryDataAvailable(req.0, &mut avail) == 0 {
                return Err(format!("WinHTTP: lỗi khi tải (mã {})", last_error()));
            }
            if avail == 0 {
                break;
            }
            let start = body.len();
            if start + avail as usize > MAX_BODY {
                return Err("phản hồi quá lớn".into());
            }
            body.resize(start + avail as usize, 0);
            let mut read = 0u32;
            if WinHttpReadData(req.0, body[start..].as_mut_ptr().cast(), avail, &mut read) == 0 {
                return Err(format!("WinHTTP: lỗi khi đọc (mã {})", last_error()));
            }
            body.truncate(start + read as usize);
        }
        Ok(Response {
            status,
            location,
            body,
        })
    }
}
