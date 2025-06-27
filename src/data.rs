use chrono::NaiveDate;
use ::serde_email::Email;

#[derive(Debug, Clone)]
pub struct Dancer {
    pub name: String,
    pub email: Option<Email>,
    pub attendances: Vec<Attendance>,
    pub klippe_korts: Vec<KlippeKort>,
}

impl Dancer {
    pub fn from_name(name: &str) -> Self {
        Self {
            name: name.to_string(),
            email: None,
            attendances: vec![],
            klippe_korts: vec![],
        }
    }
}

#[derive(Debug, Clone)]
pub struct Attendance {
    pub lesson: Lesson,
    pub klippe_kort: Option<KlippeKort>,
    pub dancer: Dancer,
}

#[derive(Debug, Clone)]
pub struct KlippeKort {
    pub dancer: Dancer,
    pub klipps: i32,
    pub created_at: NaiveDate,
}

#[derive(Debug, Clone)]
pub struct Lesson {
    pub date: NaiveDate,
    pub attendances: Vec<Attendance>,
}

impl Lesson {
    pub fn from_ymd(year: i32, month: u32, day: u32) -> Self {
        Lesson {
            date: NaiveDate::from_ymd_opt(year, month, day).unwrap(),
            attendances: Vec::new(),
        }
    }
}

pub struct Repository {
    pub lessons: Vec<Lesson>,
    pub dancers: Vec<Dancer>,
}

impl Repository {
    pub fn new() -> Self {
        let dancers = vec![
            Dancer::from_name("Amund Tore Kildalen"),
            Dancer::from_name("Long Thi Nguyen"),
            Dancer::from_name("Meier Taarud"),
            Dancer::from_name("Frank Olaf Sem-Jacobsen"),
            Dancer::from_name("Monica Iselin Evang"),
            Dancer::from_name("Kristian Fredheim"),
            Dancer::from_name("Lena"),
            Dancer::from_name("Jørn-Ingo"),
            Dancer::from_name("Solfried Stav"),
            Dancer::from_name("Jette"),
            Dancer::from_name("Odd-Arne"),
            Dancer::from_name("Gudveig"),
            Dancer::from_name("Uliana"),
            Dancer::from_name("Elise Sørnes"),
            Dancer::from_name("Vegard Talleraas"),
            Dancer::from_name("Anica Morch"),
            Dancer::from_name("Eirik Berge"),
            Dancer::from_name("Stine Berge"),
            Dancer::from_name("Trude"),
            Dancer::from_name("Therese"),
        ];

        let lessons = vec![
            Lesson::from_ymd(2025, 4, 27),
            Lesson::from_ymd(2025, 5, 4),
            Lesson::from_ymd(2025, 5, 11),
            Lesson::from_ymd(2025, 5, 18),
            Lesson::from_ymd(2025, 5, 25),
            Lesson::from_ymd(2025, 6, 1),
            Lesson::from_ymd(2025, 6, 8),
            Lesson::from_ymd(2025, 6, 15),
        ];

        let mut repository = Repository { lessons, dancers };

        repository.register_new_klippe_kort(0, 0);
        repository.register_new_klippe_kort(0, 1);
        repository.register_attendance(0, 2);
        repository.register_attendance(0, 5);
        repository.register_attendance(0, 6);
        repository.register_new_klippe_kort(0, 8);
        repository.register_new_klippe_kort(0, 13);
        repository.register_new_klippe_kort(0, 14);
        repository.register_new_klippe_kort(0, 15);
        repository.register_attendance(0, 16);

        repository.register_attendance(1, 0);
        repository.register_attendance(1, 1);
        repository.register_attendance(1, 2);
        repository.register_new_klippe_kort(1, 3);
        repository.register_new_klippe_kort(1, 5);
        repository.register_new_klippe_kort(1, 6);
        repository.register_attendance(1, 7);
        repository.register_attendance(1, 15);
        repository.register_new_klippe_kort(1, 16);
        repository.register_new_klippe_kort(1, 17);
        repository.register_attendance(1, 18);

        repository.register_attendance(2, 0);
        repository.register_attendance(2, 1);
        repository.register_attendance(2, 5);
        repository.register_attendance(2, 6);
        repository.register_new_klippe_kort(2, 10);
        repository.register_new_klippe_kort(2, 11);
        repository.register_attendance(2, 15);
        repository.register_new_klippe_kort(2, 18);

        repository
    }

    fn register_attendance(&mut self, lesson_idx: usize, dancer_idx: usize) {
        let dancer = &mut self.dancers[dancer_idx];
        let lesson = &mut self.lessons[lesson_idx];
        let klippe_kort = &dancer.klippe_korts.last();

        let attendance = Attendance {
            lesson: lesson.clone(),
            klippe_kort: klippe_kort.cloned(),
            dancer: dancer.clone(),
        };

        lesson.attendances.push(attendance.clone());
        dancer.attendances.push(attendance.clone());
    }

    fn register_new_klippe_kort(&mut self, lesson_idx: usize, dancer_idx: usize) {
        let dancer = &mut self.dancers[dancer_idx];
        let lesson = &mut self.lessons[lesson_idx];

        let attendance = Attendance {
            lesson: lesson.clone(),
            klippe_kort: Some(KlippeKort {
                dancer: dancer.clone(),
                klipps: 8,
                created_at: lesson.date,
            }),
            dancer: dancer.clone(),
        };

        lesson.attendances.push(attendance.clone());
        dancer.attendances.push(attendance.clone());
    }
}
