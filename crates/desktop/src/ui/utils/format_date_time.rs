use domain::model::language::Language;
use time::PlainDateTime;
use time::macros::format_description;

pub fn format_date_time(date_time: PlainDateTime, language: &Language) -> String {
    let format = match language {
        Language::English => format_description!("[year]-[month]-[day] [hour]:[minute]:[second]"),
        Language::French => format_description!("[day]/[month]/[year] [hour]:[minute]:[second]"),
    };

    date_time.format(&format).expect("valid date-time format")
}
