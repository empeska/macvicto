use jiff::{Span, Timestamp, ZonedDateTime, civil::Date, tz::TimeZone};
use serde_json::{Value, json};
use std::{collections::HashMap, fmt};

#[derive(Default, Debug)]
pub struct Heatmap {
    cells: HashMap<Date, i64>,
}

#[derive(Debug)]
pub enum HeatmapError {
    Json(serde_json::Error),
    Time(jiff::Error),
    InvalidFormat(&'static str),
}

impl From<serde_json::Error> for HeatmapError {
    fn from(err: serde_json::Error) -> Self {
        Self::Json(err)
    }
}
impl From<jiff::Error> for HeatmapError {
    fn from(err: jiff::Error) -> Self {
        Self::Time(err)
    }
}
impl From<&'static str> for HeatmapError {
    fn from(msg: &'static str) -> Self {
        Self::InvalidFormat(msg)
    }
}

impl fmt::Display for Heatmap {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut entries: Vec<_> = self.cells.iter().collect();
        entries.sort_by_key(|(date, _)| *date);

        writeln!(f, "{{")?;
        for (key, value) in entries {
            writeln!(f, "  {}: {},", key, value)?;
        }
        write!(f, "}}")
    }
}

impl fmt::Display for HeatmapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Json(err) => write!(f, "JSON parse error: {err}"),
            Self::Time(err) => write!(f, "Timestamp error: {err}"),
            Self::InvalidFormat(msg) => {
                write!(f, "Invalid heatmap format: {msg}")
            }
        }
    }
}

impl std::error::Error for HeatmapError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Json(err) => Some(err),
            Self::Time(err) => Some(err),
            Self::InvalidFormat(_) => None,
        }
    }
}

impl Heatmap {
    pub fn new() -> Self {
        Self::default()
    }

    // TODO: Poprawic nazwe
    pub fn add_json(&mut self, json_string: &str) -> Result<(), HeatmapError> {
        let json_val: Value = serde_json::from_str(json_string)?;
        let cell_array = json_val.as_array().ok_or("To nie jest array")?;

        // Deserializacja jsona
        for cell_val in cell_array {
            let cell_obj = cell_val.as_object().ok_or("To nie jest obiekt")?;
            let cell_timestamp = cell_obj
                .get("timestamp")
                .expect("Brak timestampu w obiekcie");
            let cell_contributions = cell_obj
                .get("contributions")
                .expect("Brak contributions w obiekcie")
                .as_i64()
                .expect("Błąd konwersji ilości kontrybucji na i64");

            // Konwersja timestamp na Date
            let cell_timestamp: Timestamp = Timestamp::from_second(
                cell_timestamp
                    .as_i64()
                    .expect("Timestamp nie przekonwertował na int"),
            )?;
            let cell_date: Date =
                cell_timestamp.to_zoned_datetime(TimeZone::system()).into();
            self.add(cell_date, cell_contributions)?;
        }
        Ok(())
    }

    // Konwertuje heatmape na json, paduje ją i dodaje wartość do każdej komórki heatmapy z jego poziomem
    // Poziom to wartosci `0 - levels` która reprezentuje znormalizowana ilosc kontrybucji
    // Json zaczyna się datą `days` dni temu a konczy na dniu dzisiejszym
    // Dni które nie występują w Heatmap są wypełniane 0 contributions i 0 level
    pub fn to_json(
        &self,
        days: u32,
        levels: u16,
    ) -> Result<Value, jiff::Error> {
        let mut result_vec: Vec<Value> = Vec::with_capacity(days as usize);
        let today: Date = ZonedDateTime::now().date();
        let start_date: Date = today.checked_sub(Span::new().days(days))?;
        eprintln!("<7>Generowanie heatmapy od {start_date} do {today}");
        // Pętla od start_date do today
        for offset in 0..=days {
            let day =
                start_date.checked_add(Span::new().days(offset as i64))?;
            let value: Value;
            // sprawdz czy day istnieje w Heatmap
            if let Some(contributions) = self.cells.get(&day) {
                value = json!({
                    "date": day.to_string(),
                    "contributions": contributions,
                    "level": 0
                });
            } else {
                value = json!({
                    "date": day.to_string(),
                    "contributions": 0,
                    "level": 0,
                });
            }
            result_vec.push(value);
        }
        result_vec = Self::normalize(result_vec, levels);
        Ok(Value::Array(result_vec))
    }
    fn normalize(mut data: Vec<Value>, levels: u16) -> Vec<Value> {
        let max = data
            .iter()
            .filter_map(|v| v["contributions"].as_i64())
            .max()
            .unwrap_or(0);

        for value in &mut data {
            let contributions = value["contributions"].as_i64().unwrap_or(0);

            let level = if max == 0 || contributions == 0 {
                0
            } else {
                ((contributions as f64 / max as f64) * levels as f64).ceil()
                    as u16
            };

            value["level"] = json!(level);
        }
        data
    }

    fn add(
        &mut self,
        date: Date,
        contributions: i64,
    ) -> Result<(), HeatmapError> {
        if let std::collections::hash_map::Entry::Vacant(e) =
            self.cells.entry(date)
        {
            e.insert(contributions);
        } else {
            *self.cells.entry(date).or_default() += contributions;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_to_json_last_5_days() -> Result<(), jiff::Error> {
        let today = ZonedDateTime::now().date();
        let d_minus_5 = today.checked_sub(Span::new().days(5))?;
        let d_minus_2 = today.checked_sub(Span::new().days(2))?;

        // Dopasuj inicjalizację do pól Twojej struktury Heatmap
        let mut heatmap = Heatmap::default();
        heatmap.add(d_minus_5, 2); // najstarszy dzień (połowa maks. wartości)
        heatmap.add(d_minus_2, 4); // wartość maksymalna -> poziom 4
        heatmap.add(today, 1); // dzisiaj

        let result = heatmap.to_json(5, 4)?;
        let entries = result.as_array().expect("Oczekiwano tablicy JSON");

        // Zakres od (today - 5 dni) do today włącznie daje 6 dni
        assert_eq!(entries.len(), 6);

        // Pierwszy dzień (5 dni temu)
        assert_eq!(
            entries[0],
            json!({
                "date": d_minus_5.to_string(),
                "contributions": 2,
                "level": 2
            })
        );

        // Brakujący dzień (4 dni temu) -> wypełniony zerami
        assert_eq!(
            entries[1],
            json!({
                "date": today.checked_sub(Span::new().days(4))?.to_string(),
                "contributions": 0,
                "level": 0
            })
        );

        // Szczyt aktywności (2 dni temu) -> maksymalny poziom 4
        assert_eq!(
            entries[3],
            json!({
                "date": d_minus_2.to_string(),
                "contributions": 4,
                "level": 4
            })
        );

        // Ostatni dzień (dzisiaj)
        assert_eq!(
            entries[5],
            json!({
                "date": today.to_string(),
                "contributions": 1,
                "level": 1
            })
        );

        Ok(())
    }
    #[test]
    fn check_print() {
        let mut heatmap = Heatmap::new();
        let date1: Date = "2009-04-13".parse().expect("Błąd parsowania date1");
        let date2: Date = "2012-12-06".parse().expect("Błąd parsowania date2");
        heatmap.add(date1, 3).expect("Błąd dodawania: ");
        heatmap.add(date1, 2).expect("Błąd dodawania: ");
        heatmap.add(date2, 2).expect("Błąd dodawania: ");
        let expected = "\
{
  2009-04-13: 5,
  2012-12-06: 2,
}";
        assert_eq!(heatmap.to_string(), expected);
    }

    #[test]
    fn example_input() {
        let mut heatmap = Heatmap::new();
        let example_json = r#"[{"timestamp":1795382100,"contributions":1},{"timestamp":1795449600,"contributions":1},{"timestamp":1795467600,"contributions":1},{"timestamp":1795484700,"contributions":1}]"#;
        heatmap.add_json(example_json).expect("Błąd dodawania: ");

        let expected = "\
{
  2026-11-22: 1,
  2026-11-23: 2,
  2026-11-24: 1,
}";

        assert_eq!(heatmap.to_string(), expected);
    }
}
