//! Các lỗi từ báo cáo QA v0.1.1 (cua_qa_report.md). Ký hiệu: `<` = Backspace, `~` = Esc.

use cua_core::{Action, Config, Engine};

fn typed(keys: &str) -> String {
    let mut e = Engine::new();
    let mut screen: Vec<char> = Vec::new();
    for k in keys.chars() {
        let a: Action = match k {
            '<' => e.backspace(),
            '~' => e.escape(),
            c => e.press(c),
        };
        for _ in 0..a.delete {
            screen.pop();
        }
        screen.extend(a.insert.chars());
        if a.pass {
            match k {
                '<' => {
                    screen.pop();
                }
                '~' => {}
                c => screen.push(c),
            }
        }
    }
    screen.into_iter().collect()
}

#[track_caller]
fn check(cases: &[(&str, &str)]) {
    let mut bad = Vec::new();
    for (keys, want) in cases {
        let got = typed(keys);
        if got != *want {
            bad.push(format!("{keys:?} -> {got:?} (muốn {want:?})"));
        }
    }
    assert!(bad.is_empty(), "sai {} ca:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn chu_lap_trong_tu_tieng_anh() {
    // Phím dấu gõ đúp rồi gõ tiếp chữ khác → từ tiếng Anh, trả về đúng phím gốc.
    check(&[
        ("error ", "error "),
        ("buffer ", "buffer "),
        ("session ", "session "),
        ("issue ", "issue "),
        ("message ", "message "),
        ("coffee ", "coffee "),
        ("current ", "current "),
        ("assert ", "assert "),
        ("worry ", "worry "),
        ("errorCode ", "errorCode "),
        ("BufferPool ", "BufferPool "),
        ("nhaaaa ", "nhaaaa "),
    ]);
    // Phím dấu lặp không liền nhau (posts, tests) → tiếng Anh.
    check(&[
        ("posts ", "posts "),
        ("tests ", "tests "),
        ("/api/posts ", "/api/posts "),
    ]);
    // Hủy dấu chủ động ở cuối từ vẫn giữ nguyên hành vi Telex.
    check(&[
        ("ass ", "as "),
        ("thiss ", "this "),
        ("aaa ", "aa "),
        ("ddd ", "dd "),
    ]);
}

#[test]
fn snake_case_va_code() {
    check(&[
        ("max_width ", "max_width "),
        ("MAX_LEN ", "MAX_LEN "),
        ("test_case ", "test_case "),
        ("has_error ", "has_error "),
        ("my_var ", "my_var "),
        ("post_id ", "post_id "),
    ]);
    // Câu tiếng Việt có dấu câu bình thường không bị ảnh hưởng.
    check(&[
        ("vieetj nam. ", "việt nam. "),
        ("tieengs vieejt, ", "tiếng việt, "),
    ]);
}

#[test]
fn luat_chinh_ta_loai_tu_tieng_anh() {
    check(&[
        ("core ", "core "),
        ("more ", "more "),
        ("gets ", "gets "),
        ("things ", "things "),
        ("pings ", "pings "),
        ("pics ", "pics "),
    ]);
    // Chữ Việt đúng chính tả không bị ảnh hưởng.
    check(&[
        ("khoer ", "khỏe "),
        ("hoef ", "hòe "),
        ("ghees ", "ghế "),
        ("nghix ", "nghĩ "),
        ("kees ", "kế "),
        ("gif ", "gì "),
        ("tinhs ", "tính "),
        ("thichs ", "thích "),
        ("caf ", "cà "),
    ]);
}

#[test]
fn tu_tieng_anh_ra_chu_viet_vo_nghia() {
    check(&[
        ("her ", "her "),
        ("hex ", "hex "),
        ("per ", "per "),
        ("war ", "war "),
        ("how ", "how "),
        ("soon ", "soon "),
    ]);
    // Trùng chữ Việt thật → giữ chữ Việt.
    check(&[
        ("rust ", "rút "),
        ("list ", "lít "),
        ("host ", "hót "),
        ("this ", "thí "),
    ]);
}

#[test]
fn backspace_giu_dung_trang_thai() {
    check(&[
        ("dduwowngf<<cj", "được"),
        ("thuwowngf<<cs", "thước"),
        ("nguoiwf<s", "ngướ"),
        ("vieet<s ", "viees "),
    ]);
}

#[test]
fn qu_khong_nuot_chu() {
    check(&[("qus", "qus"), ("qur", "qur"), ("quas", "quá")]);
}

#[test]
fn config_co_bom() {
    let c = Config::parse("\u{feff}[macros]\nbtw = \"by the way\"\n").unwrap();
    assert_eq!(c.macros["btw"], "by the way");
}

#[test]
fn chu_viet_quanh_luat_chinh_ta_moi() {
    check(&[
        ("kinh ", "kinh "),
        ("kichs ", "kích "),
        ("ghi ", "ghi "),
        ("nghe ", "nghe "),
        ("nghieeng ", "nghiêng "),
        ("ngayf ", "ngày "),
        ("gaanf ", "gần "),
        ("guwowng ", "gương "),
        ("cuwus ", "cứu "),
        ("kex ", "kẽ "),
        ("kyx ", "kỹ "),
        ("quys ", "quý "),
        ("gieets ", "giết "),
        ("ichs ", "ích "),
        ("xichs ", "xích "),
        ("tinhf ", "tình "),
        ("kichj ", "kịch "),
        ("loef ", "lòe "),
        ("xoef ", "xòe "),
        ("toes ", "tóe "),
        ("nhoef ", "nhòe "),
        ("ngoeor ", "ngoẻo "),
        ("cos ", "có "),
        ("kias ", "kía "),
        ("gox ", "gõ "),
        ("ngow ", "ngơ "),
        ("ngoaif ", "ngoài "),
        ("coong ", "công "),
        ("kheos ", "khéo "),
        ("gifn ", "gìn "),
    ]);
}

#[test]
fn hoi_quy_v014() {
    // Kéo dài chữ chỉ áp cho nguyên âm không dấu phụ, lặp đúng 1 chữ.
    check(&[
        ("await ", "await "),
        ("award ", "award "),
        ("aware ", "aware "),
        ("away ", "away "),
        ("awake ", "awake "),
        ("cowork ", "cowork "),
        ("coworker ", "coworker "),
    ]);
    // Hủy dấu rồi gõ tiếp mà ra chữ Việt hợp lệ thì giữ chữ Việt.
    check(&[("xooong ", "xoong "), ("booong ", "boong ")]);
    // Kéo dài chữ vẫn chạy.
    check(&[("troiwfiii ", "trờiiii "), ("ddaayyy ", "đâyyy ")]);
}

#[test]
fn tu_tieng_anh_ket_thuc_bang_phim_dup() {
    check(&[
        ("diff ", "diff "),
        ("off ", "off "),
        ("pass ", "pass "),
        ("less ", "less "),
        ("miss ", "miss "),
        ("guess ", "guess "),
        ("was ", "was "),
        ("row ", "row "),
    ]);
    // Hủy dấu chủ động vẫn giữ.
    check(&[("ass ", "as "), ("thiss ", "this "), ("ddz ", "ddz ")]);
}

#[test]
fn go_dup_huy_dau_giua_tu() {
    // Hủy dấu chủ động rồi gõ tiếp phụ âm cuối: giữ 1 chữ (Telex chuẩn).
    check(&[
        ("tesst ", "test "),
        ("lisst ", "list "),
        ("hosst ", "host "),
        ("fast ", "fast "),
        ("resst ", "rest "),
        ("Tesst ", "Test "),
    ]);
    // Bấm Esc cũng ra đúng phím gốc.
    check(&[("test~ ", "test ")]);
    // Chữ đôi tiếng Anh (sau chữ đôi là nguyên âm, l, s…) vẫn trả về đúng.
    check(&[
        ("error ", "error "),
        ("buffer ", "buffer "),
        ("session ", "session "),
        ("offline ", "offline "),
        ("offset ", "offset "),
        ("xooong ", "xoong "),
        ("nhaaaa ", "nhaaaa "),
    ]);
}

#[test]
fn mot_luat_go_dup_phim_dau() {
    // Phím dấu gõ 2 lần liền = 1 chữ, áp dụng cho mọi từ.
    check(&[
        ("tesst ", "test "),
        ("errror ", "error "),
        ("passs ", "pass "),
        ("bufffer ", "buffer "),
        ("sesssion ", "session "),
        ("lisst ", "list "),
        ("russt ", "rust "),
        ("test~ ", "test "),
    ]);
    // Gõ bình thường vẫn tự nhận tiếng Anh.
    check(&[
        ("error ", "error "),
        ("pass ", "pass "),
        ("buffer ", "buffer "),
    ]);
    // Nguyên âm lặp là kéo dài chữ, không theo luật này.
    check(&[("nhaaaa ", "nhaaaa "), ("troiwfiii ", "trờiiii ")]);
}

#[test]
fn deep_qa_v018_loi_core() {
    check(&[
        // Chữ đôi trước phụ âm trong từ ghép tiếng Anh.
        ("passport ", "passport "),
        ("passcode ", "passcode "),
        ("offtopic ", "offtopic "),
        ("offprint ", "offprint "),
        // Mất ≥ 2 ký tự so với phím gõ → không phải hủy dấu chủ động.
        ("tariff ", "tariff "),
        // Kéo dài chữ chỉ sau âm tiết Việt hoàn chỉnh.
        ("woo ", "woo "),
        // c + âm đệm oa/oă/oe/uâ/uê/uy không có trong tiếng Việt (phải là qu).
        ("coast ", "coast "),
        ("coax ", "coax "),
        // Contractions.
        ("isn't ", "isn't "),
        ("hasn't ", "hasn't "),
        ("doesn't ", "doesn't "),
    ]);
    // Vẫn giữ: hủy dấu chủ động, chữ Việt với c/qu.
    check(&[
        ("tesst ", "test "),
        ("lisst ", "list "),
        ("cuar ", "của "),
        ("quaans ", "quấn "),
        ("cuoocj ", "cuộc "),
        ("troiwfiii ", "trờiiii "),
    ]);
}

#[test]
fn esc_chan_bung_macro() {
    let mut e = Engine::new();
    e.set_macros(
        [("dc".to_string(), "được".to_string())]
            .into_iter()
            .collect(),
    );
    let mut screen = String::new();
    for k in "dc".chars() {
        let a = e.press(k);
        screen.push_str(&a.insert);
        if a.pass {
            screen.push(k);
        }
    }
    let a = e.escape();
    assert_eq!(a.delete, 0);
    let a = e.press(' ');
    assert_eq!(
        (a.delete, a.insert.as_str(), a.pass),
        (0, "", true),
        "Esc rồi Space không bung macro"
    );
}

#[test]
fn cu_phap_code_mo_rong() {
    check(&[
        // Email, handle, hashtag, biến, cờ CLI.
        ("user@host.com ", "user@host.com "),
        ("admin@test.io ", "admin@test.io "),
        ("@rust ", "@rust "),
        ("#list ", "#list "),
        ("$var ", "$var "),
        ("--test-threads ", "--test-threads "),
        // Đường dẫn: tuyệt đối, hoặc có từ 2 dấu '/'.
        ("/usr/local/bin ", "/usr/local/bin "),
        ("src/test/post.rs ", "src/test/post.rs "),
        ("api/docs/list ", "api/docs/list "),
        // Tên file / thuộc tính.
        ("test.rs ", "test.rs "),
        ("docs.md ", "docs.md "),
        ("box.css ", "box.css "),
        ("req.post ", "req.post "),
    ]);
    // Tiếng Việt với dấu câu không bị ảnh hưởng.
    check(&[
        ("anh/chij ", "anh/chị "),
        ("cos/khoong ", "có/không "),
        ("Vieejt-Anh ", "Việt-Anh "),
        ("TP.HCM ", "TP.HCM "),
        ("Vieejt.Nam ", "Việt.Nam "),
        ("vieetj nam. ", "việt nam. "),
    ]);
}

#[test]
fn go_tu_do_mu_d_uo() {
    check(&[
        // Dấu mũ gõ sau phụ âm cuối.
        ("vietej ", "việt "),
        ("khongo ", "không "),
        ("tene ", "tên "),
        ("VIETEJ ", "VIỆT "),
        ("caanf ", "cần "),
        ("canaf ", "cần "),
        ("tienge ", "tiêng "),
        ("tienges ", "tiếng "),
        // d gõ sau.
        ("dangwd ", "đăng "),
        ("dangwfd ", "đằng "),
        ("duwowngd ", "đương "),
        ("dongd ", "đong "),
        // ưo luôn là ươ khi có chữ theo sau.
        ("nguwoif ", "người "),
        ("dduwongf ", "đường "),
        // mọe.
        ("moej ", "mọe "),
        // Mũ gõ sau, vần không có phụ âm cuối: ôi, âu, ây, êu, uôi.
        ("toio ", "tôi "),
        ("toiof ", "tồi "),
        ("TOIO ", "TÔI "),
        ("hoio ", "hôi "),
        ("daua ", "dâu "),
        ("keue ", "kêu "),
        ("cuoio ", "cuôi "),
        // Dấu hỏi sau mũ gõ sau (lỗi cũ: "r" sau mũ bị coi là tiếng Anh).
        ("khongor ", "khổng "),
        ("tienger ", "tiểng "),
        ("oior ", "ổi "),
        ("daydar ", "đẩy "),
        // qu + mũ gõ sau.
        ("quaya ", "quây "),
        ("quayaj ", "quậy "),
        ("quoio ", "quôi "),
        // d gõ sau, vần mở 2 nguyên âm hoặc có w.
        ("daod ", "đao "),
        ("doidj ", "đọi "),
        ("diadj ", "địa "),
        ("dowd ", "đơ "),
        // Dấu thanh trước dấu mũ gõ sau (vần có phụ âm cuối hoặc 2 nguyên âm).
        ("vietje ", "việt "),
        ("tiengse ", "tiếng "),
        ("khongfo ", "khồng "),
        ("toifo ", "tồi "),
        ("dauja ", "dậu "),
        ("VIETJE ", "VIỆT "),
    ]);
}

#[test]
fn go_tu_do_khong_pha_tieng_anh() {
    check(&[
        ("data ", "data "),
        // Mũ gõ sau rồi ngay "r" là đuôi -or/-er tiếng Anh, không phải "hổn".
        ("honor ", "honor "),
        ("queue ", "queue "),
        ("sense ", "sense "),
        ("tense ", "tense "),
        ("dense ", "dense "),
        ("reuse ", "reuse "),
        ("refuse ", "refuse "),
        ("these ", "these "),
        ("reset ", "reset "),
        ("mama ", "mama "),
        ("nana ", "nana "),
        ("mono ", "mono "),
        ("maya ", "maya "),
        ("congo ", "congo "),
        ("bongo ", "bongo "),
        ("donor ", "donor "),
        ("donors ", "donors "),
        ("deed ", "deed "),
        ("dead ", "dead "),
        ("died ", "died "),
        ("here ", "here "),
        ("there ", "there "),
        ("were ", "were "),
        ("area ", "area "),
        ("code ", "code "),
        ("node ", "node "),
        ("more ", "more "),
        ("logo ", "logo "),
        ("solo ", "solo "),
        ("haha ", "haha "),
        ("hehe ", "hehe "),
        ("papa ", "papa "),
        ("did ", "did "),
        ("dad ", "dad "),
        ("dead ", "dead "),
        ("done ", "done "),
        ("demo ", "demo "),
        ("base ", "base "),
        ("name ", "name "),
        ("make ", "make "),
        ("echo ", "echo "),
        ("java ", "java "),
        ("banana ", "banana "),
    ]);
}
