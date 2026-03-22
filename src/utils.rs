pub fn digits(mut n: u64) -> usize { let mut d=1; while n>=10 { n/=10; d+=1; } d }

pub fn format_time_simple(secs: i64) -> String { if secs <= 0 { "-".to_string() } else { secs.to_string() } }
