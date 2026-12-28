use super::{at, attr, nodes, with_role};
use crate::rating::{Rating, RatingDisplay, Words};
use crate::{Key, Reply, Target};
use ui::a11y::{focus_order, tree, Role};
use ui::element::Element;

const ENGLISH: Words<'_> = Words {
    value: &|half_stars, max| format!("{} out of {max}", f32::from(half_stars) / 2.0),
};

fn chose(at: usize) -> Reply {
    Reply { focus: Some(Target::Item(at)), chose: Some(at) }
}

#[test]
fn arrows_choose_and_wrap_in_both_directions() {
    let mut rating = Rating::new("Rating", 5);
    assert_eq!(rating.value(), None);
    assert_eq!(rating.key(Key::Right), chose(1));
    assert_eq!(rating.key(Key::Down), chose(2));
    assert_eq!(rating.value(), Some(3));
    assert_eq!(rating.key(Key::Up), chose(1));
    assert_eq!(rating.key(Key::Left), chose(0));
    assert_eq!(rating.key(Key::Up), chose(4));
    assert_eq!(rating.value(), Some(5));
    assert_eq!(rating.key(Key::Down), chose(0));
    assert_eq!(rating.key(Key::Left), chose(4));
    assert_eq!(rating.key(Key::Right), chose(0));

    let mut single = Rating::new("Rating", 0);
    assert_eq!(single.key(Key::Left), chose(0));
    assert_eq!(single.key(Key::Right), Reply::default());
    assert_eq!(single.value(), Some(1));
}

#[test]
fn the_rating_is_a_named_radio_group_with_one_tab_stop() {
    let mut rating = Rating::new("Review rating", 5);
    let empty = rating.view(&ENGLISH).unwrap();
    assert_eq!(tree(&empty).role, Role::Other("radiogroup".to_string()));
    assert_eq!(tree(&empty).name, "Review rating");
    let radios = with_role(&empty, Role::Radio);
    assert_eq!(radios.len(), 5);
    assert!(radios.iter().all(|radio| radio.states.checked == Some(false)));
    assert_eq!(focus_order(&empty), [radios[0].path.clone()]);
    assert_eq!(nodes(&empty).len(), 6, "the star glyphs have no roles of their own");

    assert_eq!(rating.press(2), chose(2));
    let checked = rating.view(&ENGLISH).unwrap();
    let radios = with_role(&checked, Role::Radio);
    let states: Vec<_> = radios.iter().map(|radio| radio.states.checked).collect();
    assert_eq!(states, [Some(false), Some(false), Some(true), Some(false), Some(false)]);
    assert_eq!(radios[2].name, "3 out of 5");
    assert_eq!(focus_order(&checked), [radios[2].path.clone()]);
    let fills: Vec<_> = radios.iter().map(|radio| {
        let mut star = radio.path.clone();
        star.push(0);
        attr(&checked, &star, "data-state").unwrap()
    }).collect();
    assert_eq!(fills, ["full", "full", "full", "empty", "empty"]);
}

#[test]
fn space_or_enter_checks_the_focused_star_and_pressing_it_again_keeps_it_checked() {
    assert_eq!(Rating::new("Rating", 5).key(Key::Enter), chose(0));
    let mut rating = Rating::new("Rating", 5);
    assert_eq!(rating.key(Key::Tab), Reply::default());
    assert_eq!(rating.key(Key::BackTab), Reply::default());
    assert_eq!(rating.value(), None);
    assert_eq!(rating.key(Key::Space), chose(0));
    assert_eq!(rating.key(Key::Space), Reply::default());
    assert_eq!(rating.value(), Some(1));
    assert_eq!(rating.press(usize::MAX), Reply::default());
    assert_eq!(rating.value(), Some(1));
}

#[test]
fn a_read_only_rating_is_one_named_image_with_half_stars() {
    let shown = RatingDisplay::new(5, 7).view(&ENGLISH).unwrap();
    let image = tree(&shown);
    assert_eq!(image.role, Role::Image);
    assert_eq!(image.name, "3.5 out of 5");
    assert!(image.children.is_empty());
    assert!(focus_order(&shown).is_empty());
    let stars = at(&shown, &image.path).children();
    assert_eq!(stars.len(), 5);
    let fills: Vec<_> = (0..stars.len()).map(|at| attr(&shown, &vec![at], "data-state").unwrap()).collect();
    assert_eq!(fills, ["full", "full", "full", "half", "empty"]);
    let half = at(&shown, &vec![3]);
    assert_eq!(half.children(), &[Element::text("⯪")]);
    assert_eq!(tree(&RatingDisplay::new(5, 6).view(&ENGLISH).unwrap()).name, "3 out of 5");
    assert_eq!(tree(&RatingDisplay::new(5, u16::MAX).view(&ENGLISH).unwrap()).name, "5 out of 5");
}

#[test]
fn both_views_use_the_apps_words_for_the_number_of_half_stars() {
    let words = Words {
        value: &|half_stars, max| {
            let whole = half_stars / 2;
            let fraction = if half_stars % 2 == 0 { "" } else { ",5" };
            format!("Sur {max}, note de {whole}{fraction}")
        },
    };
    let mut rating = Rating::new("Avis", 5);
    rating.press(2);
    let shown = rating.view(&words).unwrap();
    let radio_names: Vec<_> = with_role(&shown, Role::Radio).into_iter().map(|radio| radio.name).collect();
    assert_eq!(tree(&shown).name, "Avis");
    assert_eq!(radio_names, [
        "Sur 5, note de 1", "Sur 5, note de 2", "Sur 5, note de 3", "Sur 5, note de 4", "Sur 5, note de 5",
    ]);

    let display = RatingDisplay::new(5, 7).view(&words).unwrap();
    assert_eq!(tree(&display).name, "Sur 5, note de 3,5");
}
