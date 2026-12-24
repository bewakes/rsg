use std::{collections::BTreeMap, path::PathBuf};

use chrono::{DateTime, Datelike, NaiveDate, NaiveDateTime, Utc};
use serde::{Deserialize, Deserializer, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostMetadata {
    pub title: String,
    #[serde(deserialize_with = "deserialize_flexible_date")]
    pub date: DateTime<Utc>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub template: Option<String>,
    #[serde(default)]
    pub draft: bool,
    #[serde(default)]
    pub description: Option<String>,
}

impl PostMetadata {}

/// Minimal post metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostMetaMin {
    pub slug: String,
    pub title: String,
    pub date: DateTime<Utc>,
    pub formatted_date: String,
    pub formatted_full_date: String,
    pub iso_date: String,
    pub excerpt: String,
    pub reading_time: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct Post {
    pub slug: String,
    pub metadata: PostMetadata,
    pub content: String,
    pub path: PathBuf,
    pub html_content: String,
    pub excerpt: String,
    pub reading_time: u32,
}

impl Post {
    pub fn to_min_meta(&self) -> PostMetaMin {
        let date = self.metadata.date;
        PostMetaMin {
            title: self.metadata.title.clone(),
            slug: self.slug.clone(),
            date,
            formatted_date: format!("{} {}", date.format("%b"), date.day()),
            formatted_full_date: format!("{} {}, {}", date.format("%b"), date.day(), date.year()),
            iso_date: date.format("%Y-%m-%d").to_string(),
            excerpt: self.excerpt.clone(),
            reading_time: self.reading_time,
        }
    }

    pub fn group_by_year(posts: &[Post]) -> Vec<YearGroup> {
        let mut posts_by_year: BTreeMap<i32, Vec<PostMetaMin>> = BTreeMap::new();

        for p in posts {
            let year = p.metadata.date.year();
            posts_by_year.entry(year).or_default().push(p.to_min_meta());
        }
        let posts_by_year: Vec<_> = posts_by_year
            .into_iter()
            .rev() // Most recent first
            .map(|(year, mut posts_meta)| {
                // Sort posts within year by date descending (most recent first)
                posts_meta.sort_by(|a, b| b.date.cmp(&a.date));
                YearGroup {
                    year,
                    posts: posts_meta,
                }
            })
            .collect();
        posts_by_year
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct YearGroup {
    pub year: i32,
    pub posts: Vec<PostMetaMin>,
}

pub fn deserialize_flexible_date<'de, D>(deserializer: D) -> Result<DateTime<Utc>, D::Error>
where
    D: Deserializer<'de>,
{
    let date_str: String = String::deserialize(deserializer)?;
    parse_flexible_date(&date_str)
        .ok_or_else(|| serde::de::Error::custom(format!("Unable to parse date: {}", date_str)))
}

fn parse_flexible_date(date_str: &str) -> Option<DateTime<Utc>> {
    let date_str = date_str.trim();

    // Try ISO 8601 formats first
    if let Ok(dt) = DateTime::parse_from_rfc3339(date_str) {
        return Some(dt.with_timezone(&Utc));
    }

    if let Ok(dt) = DateTime::parse_from_str(date_str, "%Y-%m-%dT%H:%M:%S%z") {
        return Some(dt.with_timezone(&Utc));
    }

    // Try various date-only formats
    let date_formats = [
        "%Y-%m-%d",  // 2024-01-15
        "%d/%m/%Y",  // 15/01/2024
        "%m/%d/%Y",  // 01/15/2024
        "%d-%m-%Y",  // 15-01-2024
        "%m-%d-%Y",  // 01-15-2024
        "%B %d, %Y", // January 15, 2024
        "%b %d, %Y", // Jan 15, 2024
        "%d %B %Y",  // 15 January 2024
        "%d %b %Y",  // 15 Jan 2024
        "%Y/%m/%d",  // 2024/01/15
    ];

    for format in &date_formats {
        if let Ok(naive_date) = NaiveDate::parse_from_str(date_str, format) {
            if let Some(naive_datetime) = naive_date.and_hms_opt(0, 0, 0) {
                return Some(DateTime::from_naive_utc_and_offset(naive_datetime, Utc));
            }
        }
    }

    // Try datetime formats without timezone
    let datetime_formats = [
        "%Y-%m-%d %H:%M:%S", // 2024-01-15 14:30:00
        "%Y-%m-%d %H:%M",    // 2024-01-15 14:30
        "%d/%m/%Y %H:%M:%S", // 15/01/2024 14:30:00
        "%m/%d/%Y %H:%M:%S", // 01/15/2024 14:30:00
    ];

    for format in &datetime_formats {
        if let Ok(naive_datetime) = NaiveDateTime::parse_from_str(date_str, format) {
            return Some(DateTime::from_naive_utc_and_offset(naive_datetime, Utc));
        }
    }

    None
}
