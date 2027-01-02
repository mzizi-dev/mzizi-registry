//! Where the boxes of a diagram stand.

use mzizi_core::data::flow::{Plan, Sizes, plan};

const SIZES: Sizes = Sizes {
    width: 154,
    beside: 21,
    between: 54,
    edge: 7,
};

fn of(boxes: usize, links: &[(usize, usize)]) -> Plan {
    plan(&vec![49; boxes], links, SIZES)
}

/// No two boxes share any room, and all of them are inside.
fn apart(plan: &Plan) {
    for (i, a) in plan.boxes.iter().enumerate() {
        assert!(a.x >= 0 && a.y >= 0, "{a:?}");
        assert!(a.x + SIZES.width <= plan.width && a.y + 49 <= plan.height);
        for b in &plan.boxes[i + 1..] {
            assert!(
                (a.x - b.x).abs() >= SIZES.width || (a.y - b.y).abs() >= 49,
                "{a:?} and {b:?} overlap"
            );
        }
    }
}

#[test]
fn one_after_another_is_one_column() {
    let plan = of(3, &[(0, 1), (1, 2)]);
    apart(&plan);
    assert_eq!(plan.width, 154 + 14);
    assert!(plan.boxes.iter().all(|b| b.x == 7));
    assert_eq!(plan.boxes[1].y - plan.boxes[0].y, 49 + 54);
    assert_eq!(plan.lines[0].len(), 2);
}

#[test]
fn a_choice_stands_over_the_middle_of_what_it_leads_to() {
    let plan = of(4, &[(0, 1), (0, 2), (1, 3), (2, 3)]);
    apart(&plan);
    assert_eq!(plan.boxes[1].y, plan.boxes[2].y);
    let middle = (plan.boxes[1].x + plan.boxes[2].x) / 2;
    assert!((plan.boxes[0].x - middle).abs() <= 1);
    assert!((plan.boxes[3].x - middle).abs() <= 1);
}

#[test]
fn a_way_back_goes_up_and_never_hangs() {
    let plan = of(3, &[(0, 1), (1, 2), (2, 0)]);
    apart(&plan);
    let (first, last) = (plan.lines[2][0], *plan.lines[2].last().unwrap());
    assert!(first.y > last.y, "it is drawn up");
    assert_ne!(plan.lines[2][0].x, plan.lines[1].last().unwrap().x);
}

#[test]
fn a_long_line_goes_round_the_box_between() {
    let plan = of(3, &[(0, 1), (1, 2), (0, 2)]);
    apart(&plan);
    let between = plan.boxes[1];
    for point in &plan.lines[2] {
        let inside = point.y > between.y && point.y < between.y + 49;
        let beside = point.x <= between.x || point.x >= between.x + SIZES.width;
        assert!(!inside || beside, "{point:?}");
    }
    assert_eq!(plan.lines[2].len(), 4);
}

#[test]
fn what_makes_no_sense_is_left_out() {
    assert_eq!(of(0, &[(0, 1)]), Plan::default());
    let plan = of(2, &[(0, 0), (0, 9), (0, 1), (0, 1)]);
    apart(&plan);
    assert!(plan.lines[0].is_empty() && plan.lines[1].is_empty());
    assert_eq!(plan.lines[2], plan.lines[3]);
}

#[test]
fn a_crowd_stays_apart_and_comes_out_the_same() {
    let links: Vec<(usize, usize)> = (0..40)
        .flat_map(|i| [(i, (i * 7 + 3) % 40), (i, (i * 3 + 1) % 40)])
        .collect();
    let plan = of(40, &links);
    apart(&plan);
    assert_eq!(plan, of(40, &links));
}
