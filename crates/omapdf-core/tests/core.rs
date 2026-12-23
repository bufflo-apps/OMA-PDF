use omapdf_core::*;

#[test]
fn ranges() {
    assert_eq!(parse_page_range("", 5).unwrap(), vec![1, 2, 3, 4, 5]);
    assert_eq!(parse_page_range("all", 3).unwrap(), vec![1, 2, 3]);
    assert_eq!(parse_page_range("1-3,5,8-", 10).unwrap(), vec![1, 2, 3, 5, 8, 9, 10]);
    assert_eq!(parse_page_range("-2", 4).unwrap(), vec![1, 2]);
    assert_eq!(parse_page_range("3,1-2,3", 5).unwrap(), vec![3, 1, 2]); // order kept, dup dropped
    assert!(parse_page_range("0", 5).is_err());
    assert!(parse_page_range("6", 5).is_err());
    assert!(parse_page_range("4-2", 5).is_err());
    assert!(parse_page_range("a", 5).is_err());
    assert!(parse_page_range("1,,2", 5).is_err());
}

#[test]
fn runs_and_labels() {
    assert_eq!(contiguous_runs(&[1, 2, 3, 5, 8, 9]), vec![(1, 3), (5, 5), (8, 9)]);
    assert_eq!(page_label(&[3]), "p3");
    assert_eq!(page_label(&[2, 3, 4]), "p2-4");
}

#[test]
fn split_plans() {
    assert_eq!(split_plan("each", "", 1, 3).unwrap(), vec![vec![1], vec![2], vec![3]]);
    assert_eq!(split_plan("every", "", 2, 5).unwrap(), vec![vec![1, 2], vec![3, 4], vec![5]]);
    assert_eq!(split_plan("ranges", "1-2,4-", 1, 5).unwrap(), vec![vec![1, 2], vec![4, 5]]);
    assert!(split_plan("every", "", 0, 5).is_err());
    assert!(split_plan("ranges", "", 1, 5).is_err());
    assert!(split_plan("nope", "", 1, 5).is_err());
}

#[test]
fn pdfinfo_parse() {
    let text = "Title:          Hello\nAuthor:         Bufflo\nPages:          12\nPage size:      595 x 842 pts (A4)\nPDF version:    1.7\nEncrypted:      no\n";
    let info = parse_pdfinfo(text);
    assert_eq!(info.title, "Hello");
    assert_eq!(info.author, "Bufflo");
    assert_eq!(info.pages, 12);
    assert_eq!(info.pdf_version, "1.7");
}

#[test]
fn output_safety() {
    // output == input is always refused
    assert!(check_output(&["/tmp/a.pdf".into()], "/tmp/a.pdf", true).is_err());
    // empty output refused
    assert!(check_output(&["/tmp/a.pdf".into()], "", true).is_err());
    // missing folder refused
    assert!(check_output(&["/tmp/a.pdf".into()], "/no/such/dir/out.pdf", true).is_err());
}

#[test]
fn settings_normalize() {
    let mut s = Settings { theme: "bogus".into(), language: "fr".into(), last_dir: String::new() };
    s.normalize();
    assert_eq!(s.theme, "caramel");
    assert_eq!(s.language, "en");
    assert_eq!(THEMES.len(), 10);
}
