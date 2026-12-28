use super::{node, with_role};
use crate::toast::{Kind, Toaster};
use crate::Key;
use ui::a11y::Role;

#[test]
fn toasts_close_after_their_time_or_by_hand() {
    let mut toaster = Toaster::new();
    let saved = toaster.push("Saved", Kind::Success, Some(3000));
    let failed = toaster.push("Upload failed", Kind::Error, None);
    let sent = toaster.push("Sent", Kind::Info, Some(1000));
    assert_eq!(toaster.tick(999), Vec::<u64>::new());
    assert_eq!(toaster.tick(1), vec![sent]);
    assert_eq!(toaster.tick(5000), vec![saved]);
    assert_eq!(toaster.toasts().len(), 1, "no time: stays");
    assert!(toaster.dismiss(failed));
    assert!(!toaster.dismiss(failed));
    let first = toaster.push("a", Kind::Info, None);
    let newest = toaster.push("b", Kind::Info, None);
    assert_eq!(toaster.key(Key::Escape), Some(newest), "Escape closes the newest");
    assert_eq!(toaster.key(Key::Enter), None);
    assert_eq!(toaster.toasts()[0].id, first);
}

#[test]
fn errors_are_announced_at_once_and_the_rest_politely() {
    let mut toaster = Toaster::new();
    let empty = toaster.view("Close").unwrap();
    assert_eq!(with_role(&empty, Role::Status).len(), 1, "regions exist before the first toast");
    assert_eq!(with_role(&empty, Role::Alert).len(), 1);
    toaster.push("Saved", Kind::Success, None);
    toaster.push("Upload failed", Kind::Error, None);
    let view = node("div", &[], vec![toaster.view("Close").unwrap()]);
    let region = with_role(&view, Role::Region);
    assert_eq!(region[0].name, "Notifications");
    let status = &with_role(&view, Role::Status)[0];
    let alert = &with_role(&view, Role::Alert)[0];
    let texts = |node: &ui::a11y::A11yNode| -> Vec<String> {
        let mut out = Vec::new();
        fn walk(node: &ui::a11y::A11yNode, out: &mut Vec<String>) {
            if node.role == Role::Text {
                out.push(node.name.clone());
            }
            node.children.iter().for_each(|child| walk(child, out));
        }
        walk(node, &mut out);
        out
    };
    assert_eq!(texts(status), ["Saved"]);
    assert_eq!(texts(alert), ["Upload failed"]);
    let buttons: Vec<String> = with_role(&view, Role::Button).into_iter().map(|button| button.name).collect();
    assert_eq!(buttons, ["Close: Saved", "Close: Upload failed"]);
}
