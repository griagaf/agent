pub(super) struct Sample {
    pub matched: Option<bool>,
    pub event_ms: u128,
    pub dispatch_us: u128,
    pub injection_us: u128,
    pub resolve_us: u128,
}

pub(super) fn print(samples: &[Sample]) {
    println!("click,matched,event_ms,dispatch_us,injection_us,uia_us");
    for (index, sample) in samples.iter().enumerate() {
        let verdict = match sample.matched {
            Some(true) => "yes",
            Some(false) => "no",
            None => "uia_error",
        };
        println!(
            "{},{verdict},{},{},{},{}",
            index + 1,
            sample.event_ms,
            sample.dispatch_us,
            sample.injection_us,
            sample.resolve_us,
        );
    }
    let matched = samples
        .iter()
        .filter(|sample| sample.matched == Some(true))
        .count();
    println!("# matches={matched}/{} keyboard=ok", samples.len());
    println!(
        "# event_median_ms={}",
        median(samples.iter().map(|sample| sample.event_ms))
    );
    println!(
        "# dispatch_median_us={}",
        median(samples.iter().map(|sample| sample.dispatch_us))
    );
    println!(
        "# injection_median_us={}",
        median(samples.iter().map(|sample| sample.injection_us))
    );
    println!(
        "# uia_median_us={}",
        median(samples.iter().map(|sample| sample.resolve_us))
    );
}

fn median(values: impl Iterator<Item = u128>) -> f64 {
    let mut values: Vec<_> = values.collect();
    values.sort_unstable();
    let middle = values.len() / 2;
    let left = (values.len() - 1) / 2;
    (values[left] as f64 + values[middle] as f64) / 2.0
}
