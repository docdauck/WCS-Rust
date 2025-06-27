use chrono::NaiveDate;
use ::serde_email::Email;

#[derive(Debug)]
pub struct Dancer {
    pub name: String,
    pub email: Email,
    pub attendances: Vec<Attendance>,
    pub klippe_korts: Vec<KlippeKort>,
    pub is_member: bool,
}

#[derive(Debug)]
pub struct Attendance {
    pub lesson: Lesson,
    pub klippe_kort: Option<KlippeKort>,
    pub dancer: Dancer,
}

#[derive(Debug)]
pub struct KlippeKort {
    pub dancer: Dancer,
    pub klipps: i32,
    pub created_at: NaiveDate,
}

#[derive(Debug)]
pub struct Lesson {
    pub date: NaiveDate,
    pub attendances: Vec<Attendance>,
}
