use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Debug, Default)]
pub struct SearchStats {
    pub total_searches: u64,
    #[serde(default)]
    pub estimated_cost_usd: f64,
    pub daily_counts: BTreeMap<String, u64>,
}

fn calculate_cost_usd(searches: u64) -> f64 {
    (searches as f64 * 0.014 * 10000.0).round() / 10000.0
}

pub fn get_stats_path() -> Option<PathBuf> {
    let base_dir = dirs::data_local_dir().or_else(dirs::data_dir)?;
    let dir = base_dir.join("search");
    fs::create_dir_all(&dir).ok()?;
    Some(dir.join("stats.json"))
}

pub fn load_stats() -> SearchStats {
    let Some(path) = get_stats_path() else {
        return SearchStats::default();
    };
    if !path.exists() {
        return SearchStats::default();
    }
    let mut stats: SearchStats = fs::read_to_string(&path)
        .ok()
        .and_then(|c| serde_json::from_str(&c).ok())
        .unwrap_or_default();
    stats.estimated_cost_usd = calculate_cost_usd(stats.total_searches);
    stats
}

pub fn record_search() {
    let Some(path) = get_stats_path() else {
        return;
    };
    let lock_path = path.with_extension("lock");

    let Ok(lock_file) = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&lock_path)
    else {
        return;
    };

    if fs2::FileExt::lock_exclusive(&lock_file).is_err() {
        return;
    }

    let mut stats = load_stats();
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    *stats.daily_counts.entry(today).or_insert(0) += 1;
    stats.total_searches += 1;
    stats.estimated_cost_usd = calculate_cost_usd(stats.total_searches);

    let temp_path = path.with_extension("tmp");
    if let Ok(file) = fs::File::create(&temp_path)
        && serde_json::to_writer_pretty(file, &stats).is_ok()
    {
        let _ = fs::rename(temp_path, path);
    }

    let _ = fs2::FileExt::unlock(&lock_file);
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_search_stats_serialization() {
        let mut stats = SearchStats {
            total_searches: 5,
            estimated_cost_usd: 0.07,
            ..Default::default()
        };
        stats.daily_counts.insert("2026-07-29".to_string(), 5);

        let json = serde_json::to_string(&stats).unwrap();
        let parsed: SearchStats = serde_json::from_str(&json).unwrap();

        assert_eq!(parsed.total_searches, 5);
        assert_eq!(parsed.estimated_cost_usd, 0.07);
        assert_eq!(parsed.daily_counts.get("2026-07-29"), Some(&5));
    }

    #[test]
    fn test_record_search_file_operations() {
        let temp_dir = tempdir().unwrap();
        let stats_path = temp_dir.path().join("stats.json");

        let record = |path: &PathBuf| {
            let l_path = path.with_extension("lock");
            let lock_file = fs::OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .truncate(false)
                .open(&l_path)
                .unwrap();

            fs2::FileExt::lock_exclusive(&lock_file).unwrap();

            let mut stats: SearchStats = if path.exists() {
                fs::read_to_string(path)
                    .ok()
                    .and_then(|c| serde_json::from_str(&c).ok())
                    .unwrap_or_default()
            } else {
                SearchStats::default()
            };

            let today = chrono::Local::now().format("%Y-%m-%d").to_string();
            *stats.daily_counts.entry(today).or_insert(0) += 1;
            stats.total_searches += 1;
            stats.estimated_cost_usd = calculate_cost_usd(stats.total_searches);

            let tmp_path = path.with_extension("tmp");
            let file = fs::File::create(&tmp_path).unwrap();
            serde_json::to_writer_pretty(file, &stats).unwrap();
            fs::rename(tmp_path, path).unwrap();

            let _ = fs2::FileExt::unlock(&lock_file);
        };

        record(&stats_path);
        record(&stats_path);

        let content = fs::read_to_string(&stats_path).unwrap();
        let loaded: SearchStats = serde_json::from_str(&content).unwrap();

        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        assert_eq!(loaded.total_searches, 2);
        assert_eq!(loaded.estimated_cost_usd, 0.028);
        assert_eq!(loaded.daily_counts.get(&today), Some(&2));
    }
}
