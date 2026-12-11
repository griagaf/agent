const CASES: &str = include_str!("../cases.tsv");
const CASE_COUNT: usize = 10;

pub(super) fn trial(index: usize) -> (String, usize) {
    let row = index % CASE_COUNT;
    let mut fields = CASES.lines().nth(row).unwrap().split('\t');
    let target = fields.next().unwrap();
    let candidates: Vec<_> = fields.collect();
    let rotation = (index / CASE_COUNT + row) % candidates.len();
    let mut prompt = format!("Цель: {target}\nКандидаты:\n");
    for (position, candidate) in candidates
        .iter()
        .cycle()
        .skip(rotation)
        .take(candidates.len())
        .enumerate()
    {
        use std::fmt::Write as _;
        writeln!(prompt, "{}. {candidate}", position + 1).unwrap();
    }
    (prompt, (candidates.len() - rotation) % candidates.len() + 1)
}

#[test]
fn trials_cover_all_answer_positions() {
    let answers: std::collections::BTreeSet<_> = (0..50).map(|index| trial(index).1).collect();
    assert_eq!(answers, (1..=10).collect());
    assert_eq!(CASES.lines().count(), CASE_COUNT);
    for (index, row) in CASES.lines().enumerate() {
        let fields: Vec<_> = row.split('\t').collect();
        assert_eq!(fields.len(), 11);
        for repeat in 0..5 {
            let (prompt, answer) = trial(repeat * CASE_COUNT + index);
            assert!(
                prompt
                    .lines()
                    .any(|line| line == format!("{answer}. {}", fields[1]))
            );
        }
    }
}
