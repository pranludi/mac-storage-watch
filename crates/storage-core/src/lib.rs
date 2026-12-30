#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    pub allocated: u64,
    pub logical: u64,
    pub files: u64,
}
impl std::ops::AddAssign for Size {
    fn add_assign(&mut self, rhs: Self) {
        self.allocated += rhs.allocated;
        self.logical += rhs.logical;
        self.files += rhs.files;
    }
}
#[derive(Debug, Default)]
pub struct Row {
    pub path: String,
    pub size: Option<Size>,
    pub errors: u64,
    pub skipped: u64,
    pub directory: bool,
    pub identity: Option<(u64, u64)>,
    pub modified: Option<i64>,
    pub latest_file: Option<i64>,
    pub reason: Option<&'static str>,
}
#[derive(Debug, Default)]
pub struct Scan {
    pub scope: String,
    pub rows: Vec<Row>,
    pub summary: Row,
    pub volume: Option<(u64, u64)>,
    pub visited: u64,
    pub elapsed_ms: u64,
    pub omitted: u64,
    pub diagnosis: Option<Diagnosis>,
}
impl Scan {
    pub fn delta(&self, old: &Self) -> Option<i128> {
        if self.summary.skipped != old.summary.skipped
            || self.scope != old.scope
            || self.summary.errors + old.summary.errors > 0
        {
            return None;
        }
        Some(self.summary.size?.allocated as i128 - old.summary.size?.allocated as i128)
    }
}
#[test]
fn refuse_incompatible() {
    let mut a = Scan::default();
    a.summary.size = Some(Size::default());
    let mut b = Scan::default();
    b.summary.size = Some(Size::default());
    assert_eq!(a.delta(&b), Some(0));
    b.scope = "other".into();
    assert_eq!(a.delta(&b), None);
    b.scope.clear();
    b.summary.errors = 1;
    assert_eq!(a.delta(&b), None);
}

#[derive(Debug)]
pub struct Application {
    pub name: String,
    pub id: String,
    pub version: String,
    pub path: String,
}

#[derive(Debug)]
pub struct Finding {
    pub path: String,
    pub category: &'static str,
    pub status: &'static str,
    pub evidence: String,
    pub confidence: &'static str,
    pub protection: &'static str,
    pub advice: &'static str,
    pub modified: Option<i64>,
    pub size: Option<Size>,
    pub errors: u64,
    pub skipped: u64,
    pub nested: bool,
    pub key: String,
}

#[derive(Debug, Default)]
pub struct Diagnosis {
    pub docker: Option<String>,
    pub inventory: bool,
    pub inventory_errors: u64,
    pub apps: Vec<Application>,
    pub findings: Vec<Finding>,
    // Largest single-link package archives per cache, independent of summary truncation.
    pub archives: std::collections::BTreeMap<&'static str, Vec<(u64, String)>>,
}
