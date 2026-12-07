use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

pub type Fid = u64;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum InputType {
    Text,
    Date,
    Number,
    /// Ankreuzfeld: one or more of the field's options can be ticked.
    Check,
}

/// The ticked options of an Ankreuzfeld value ("A; B").
pub fn checked_list(raw: &str) -> Vec<String> {
    raw.split(';').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum Calc {
    Sum(Vec<Fid>),
    Percent {
        of: Option<Fid>,
        percent: f64,
        max: Option<f64>,
    },
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum FieldKind {
    Input(InputType),
    Calc(Calc),
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Field {
    pub id: Fid,
    pub name: String,
    pub description: String,
    pub kind: FieldKind,
    #[serde(default)]
    pub depends_on: Vec<Fid>,
    /// Choices of an Ankreuzfeld.
    #[serde(default)]
    pub options: Vec<String>,
    /// Detailed explanation in Markdown (shown with "i"; master data).
    #[serde(default)]
    pub help: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Row {
    pub id: u64,
    pub line: String,
    pub title: String,
    pub fields: Vec<Field>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Sheet {
    pub id: u64,
    pub short: String,
    pub title: String,
    #[serde(default)]
    pub template: String,
    pub rows: Vec<Row>,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum AttKind {
    Text,
    /// A euro amount.
    Number,
    Date,
}

impl AttKind {
    pub const ALL: [AttKind; 3] = [AttKind::Text, AttKind::Number, AttKind::Date];
    pub fn label(self) -> &'static str {
        match self {
            AttKind::Text => "Text",
            AttKind::Number => "Betrag (€)",
            AttKind::Date => "Datum",
        }
    }
    /// Whether `value` fits this kind (empty always fits).
    pub fn accepts(self, value: &str) -> bool {
        let v = value.trim();
        v.is_empty()
            || match self {
                AttKind::Text => true,
                AttKind::Number => parse_num(v).is_some(),
                AttKind::Date => valid_date(v),
            }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AttField {
    pub id: u64,
    pub name: String,
    pub kind: AttKind,
    #[serde(default)]
    pub value: String,
    #[serde(default)]
    pub target: Option<Fid>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Attachment {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub pdf_path: String,
    #[serde(default)]
    pub notes: String,
    pub fields: Vec<AttField>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct PresetField {
    pub name: String,
    pub kind: AttKind,
    pub target: Option<Fid>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Preset {
    pub name: String,
    pub fields: Vec<PresetField>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct YearData {
    #[serde(default)]
    pub values: BTreeMap<Fid, String>,
    #[serde(default)]
    pub notes: BTreeMap<Fid, String>,
    #[serde(default)]
    pub done: BTreeSet<Fid>,
    /// Fields marked "Merken" – to look at again.
    #[serde(default)]
    pub marked: BTreeSet<Fid>,
    #[serde(default)]
    pub attachments: Vec<Attachment>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Data {
    pub next_id: u64,
    pub sheets: Vec<Sheet>,
    pub years: BTreeMap<i32, YearData>,
    #[serde(default)]
    pub presets: Vec<Preset>,
    #[serde(default)]
    pub ui_year: Option<i32>,
    /// One-time form updates already applied to this file.
    #[serde(default)]
    pub applied_updates: Vec<String>,
}

pub type Index = HashMap<Fid, (usize, usize, usize)>;

impl Data {
    pub fn new_id(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id
    }

    pub fn index(&self) -> Index {
        let mut m = HashMap::new();
        for (si, s) in self.sheets.iter().enumerate() {
            for (ri, r) in s.rows.iter().enumerate() {
                for (fi, f) in r.fields.iter().enumerate() {
                    m.insert(f.id, (si, ri, fi));
                }
            }
        }
        m
    }

    pub fn field(&self, idx: &Index, fid: Fid) -> Option<&Field> {
        let (si, ri, fi) = *idx.get(&fid)?;
        Some(&self.sheets[si].rows[ri].fields[fi])
    }

    pub fn field_mut(&mut self, idx: &Index, fid: Fid) -> Option<&mut Field> {
        let (si, ri, fi) = *idx.get(&fid)?;
        self.sheets.get_mut(si)?.rows.get_mut(ri)?.fields.get_mut(fi)
    }

    /// Remove a field and every reference to it.
    pub fn remove_field(&mut self, fid: Fid) {
        for s in &mut self.sheets {
            for r in &mut s.rows {
                r.fields.retain(|f| f.id != fid);
                for f in &mut r.fields {
                    f.depends_on.retain(|d| *d != fid);
                    match &mut f.kind {
                        FieldKind::Calc(Calc::Sum(ids)) => ids.retain(|d| *d != fid),
                        FieldKind::Calc(Calc::Percent { of, .. }) => {
                            if *of == Some(fid) {
                                *of = None;
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        for yd in self.years.values_mut() {
            yd.values.remove(&fid);
            yd.notes.remove(&fid);
            yd.done.remove(&fid);
            yd.marked.remove(&fid);
            for a in &mut yd.attachments {
                for af in &mut a.fields {
                    if af.target == Some(fid) {
                        af.target = None;
                    }
                }
            }
        }
        for p in &mut self.presets {
            for pf in &mut p.fields {
                if pf.target == Some(fid) {
                    pf.target = None;
                }
            }
        }
    }

    pub fn all_field_ids(&self) -> Vec<Fid> {
        self.sheets
            .iter()
            .flat_map(|s| s.rows.iter())
            .flat_map(|r| r.fields.iter())
            .map(|f| f.id)
            .collect()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Val {
    Empty,
    Num(f64),
    Text(String),
    Err(String),
}

pub struct Evaluator<'a> {
    data: &'a Data,
    year: &'a YearData,
    idx: &'a Index,
    pub cache: HashMap<Fid, Val>,
    visiting: HashSet<Fid>,
}

impl<'a> Evaluator<'a> {
    pub fn new(data: &'a Data, year: &'a YearData, idx: &'a Index) -> Self {
        Self {
            data,
            year,
            idx,
            cache: HashMap::new(),
            visiting: HashSet::new(),
        }
    }

    pub fn eval(&mut self, fid: Fid) -> Val {
        if let Some(v) = self.cache.get(&fid) {
            return v.clone();
        }
        if !self.visiting.insert(fid) {
            return Val::Err("Zirkelbezug".into());
        }
        let v = self.eval_inner(fid);
        self.visiting.remove(&fid);
        self.cache.insert(fid, v.clone());
        v
    }

    fn eval_inner(&mut self, fid: Fid) -> Val {
        let Some(field) = self.data.field(self.idx, fid) else {
            return Val::Err("Feld fehlt".into());
        };
        match field.kind.clone() {
            FieldKind::Input(t) => {
                let raw = self.year.values.get(&fid).map(|s| s.trim()).unwrap_or("");
                if !raw.is_empty() {
                    input_val(t, raw)
                } else {
                    attachment_val(self.year, fid, t)
                }
            }
            FieldKind::Calc(Calc::Sum(ids)) => {
                let mut sum = 0.0;
                for id in ids {
                    match self.eval(id) {
                        Val::Num(n) => sum += n,
                        Val::Err(e) => return Val::Err(e),
                        _ => {}
                    }
                }
                Val::Num(sum)
            }
            FieldKind::Calc(Calc::Percent { of, percent, max }) => match of {
                None => Val::Err("Basisfeld fehlt".into()),
                Some(b) => match self.eval(b) {
                    Val::Num(n) => {
                        let mut r = n * percent / 100.0;
                        if let Some(m) = max {
                            if r > m {
                                r = m;
                            }
                        }
                        Val::Num(r)
                    }
                    Val::Empty => Val::Num(0.0),
                    Val::Err(e) => Val::Err(e),
                    Val::Text(_) => Val::Err("Basis ist keine Zahl".into()),
                },
            },
        }
    }
}

pub fn input_val(t: InputType, raw: &str) -> Val {
    match t {
        InputType::Text => Val::Text(raw.to_string()),
        InputType::Check => {
            let list = checked_list(raw);
            if list.is_empty() {
                Val::Empty
            } else {
                Val::Text(list.join(", "))
            }
        }
        InputType::Date => {
            if valid_date(raw) {
                Val::Text(raw.to_string())
            } else {
                Val::Err("Datum als TT.MM.JJJJ".into())
            }
        }
        InputType::Number => match parse_num(raw) {
            Some(n) => Val::Num(n),
            None => Val::Err("keine Zahl".into()),
        },
    }
}

/// Value an input field takes from attachment fields mapped to it.
pub fn attachment_val(year: &YearData, fid: Fid, t: InputType) -> Val {
    let mut sum = 0.0;
    let mut any_num = false;
    let mut texts: Vec<String> = Vec::new();
    for a in &year.attachments {
        for af in &a.fields {
            if af.target != Some(fid) || af.value.trim().is_empty() {
                continue;
            }
            match t {
                InputType::Number => {
                    if let Some(n) = parse_num(&af.value) {
                        sum += n;
                        any_num = true;
                    }
                }
                _ => texts.push(af.value.trim().to_string()),
            }
        }
    }
    match t {
        InputType::Number if any_num => Val::Num(sum),
        InputType::Number => Val::Empty,
        _ if texts.is_empty() => Val::Empty,
        _ => Val::Text(texts.join(", ")),
    }
}

pub fn parse_num(s: &str) -> Option<f64> {
    let mut t: String = s
        .trim()
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '€' && *c != '%')
        .collect();
    if t.is_empty() {
        return None;
    }
    if t.contains(',') {
        t = t.replace('.', "").replace(',', ".");
    } else if let Some(pos) = t.rfind('.') {
        // "1.234" or "1.234.567" are thousands separators in German
        let after = &t[pos + 1..];
        if after.len() == 3 && t.matches('.').count() >= 1 && !t.starts_with('.') {
            let parts: Vec<&str> = t.split('.').collect();
            if parts[1..].iter().all(|p| p.len() == 3) {
                t = t.replace('.', "");
            }
        }
    }
    t.parse::<f64>().ok().filter(|n| n.is_finite())
}

pub fn valid_date(s: &str) -> bool {
    let p: Vec<&str> = s.trim().split('.').collect();
    if p.len() != 3 {
        return false;
    }
    let (Ok(d), Ok(m), Ok(y)) = (p[0].parse::<u32>(), p[1].parse::<u32>(), p[2].parse::<u32>()) else {
        return false;
    };
    if p[2].len() != 4 || !(1..=12).contains(&m) || d == 0 {
        return false;
    }
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let days = [31, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    d <= days[(m - 1) as usize]
}

pub fn fmt_num(n: f64) -> String {
    let neg = n < 0.0;
    let a = n.abs();
    let whole = (a.fract().abs() < 1e-9) || ((a * 100.0).round() % 100.0 == 0.0);
    let cents = (a * 100.0).round() as u128;
    let int_part = cents / 100;
    let frac = cents % 100;
    let digits = int_part.to_string();
    let mut grouped = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            grouped.push('.');
        }
        grouped.push(c);
    }
    let mut s = String::new();
    if neg && cents != 0 {
        s.push('-');
    }
    s.push_str(&grouped);
    if !whole {
        s.push_str(&format!(",{:02}", frac));
    }
    s
}

pub fn fmt_money(n: f64) -> String {
    let s = fmt_num(n);
    if s.contains(',') {
        s
    } else {
        format!("{},00", s)
    }
}

pub fn fmt_val(v: &Val) -> String {
    match v {
        Val::Empty => String::new(),
        Val::Num(n) => fmt_num(*n),
        Val::Text(t) => t.clone(),
        Val::Err(e) => format!("⚠ {}", e),
    }
}

pub fn kind_name(k: &FieldKind) -> &'static str {
    match k {
        FieldKind::Input(InputType::Text) => "Text",
        FieldKind::Input(InputType::Date) => "Datum",
        FieldKind::Input(InputType::Check) => "Ankreuzfeld",
        FieldKind::Input(InputType::Number) => "Zahl",
        FieldKind::Calc(Calc::Sum(_)) => "Summe",
        FieldKind::Calc(Calc::Percent { .. }) => "Prozentsatz",
    }
}

/// Fill `{{Feld}}` variables of a sheet's Markdown template.
pub fn render_template(data: &Data, year: i32, si: usize, vals: &HashMap<Fid, Val>) -> String {
    let sheet = &data.sheets[si];
    let mut byname: HashMap<&str, (&Field, &Row)> = HashMap::new();
    for s in &data.sheets {
        for r in &s.rows {
            for f in &r.fields {
                byname.insert(f.name.as_str(), (f, r));
            }
        }
    }
    let yd = data.years.get(&year);
    let note_of = |fid: Fid| -> String {
        yd.and_then(|y| y.notes.get(&fid)).cloned().unwrap_or_default()
    };
    let resolve = |key: &str| -> String {
        if key.eq_ignore_ascii_case("jahr") {
            return year.to_string();
        }
        if key.eq_ignore_ascii_case("notizen") {
            let mut out = String::new();
            for r in &sheet.rows {
                for f in &r.fields {
                    let n = note_of(f.id);
                    if !n.trim().is_empty() {
                        out.push_str(&format!(
                            "- **{}** (Zeile {}): {}\n",
                            f.description,
                            r.line,
                            n.trim().replace('\n', " ")
                        ));
                    }
                }
            }
            if out.is_empty() {
                out.push_str("_Keine Notizen._\n");
            }
            return out;
        }
        let (name, modifier) = match key.split_once(':') {
            Some((a, b)) => (a.trim(), b.trim().to_lowercase()),
            None => (key, String::new()),
        };
        let Some((f, r)) = byname.get(name) else {
            return format!("⚠`{}`", key);
        };
        match modifier.as_str() {
            "beschreibung" | "text" => f.description.replace('|', "/"),
            "notiz" => note_of(f.id).trim().replace('\n', " ").replace('|', "/"),
            "zeile" => r.line.clone(),
            "erklaerung" | "erklärung" | "hilfe" => f.help.trim().to_string(),
            "name" => f.name.clone(),
            _ => match vals.get(&f.id) {
                None | Some(Val::Empty) => "–".into(),
                Some(Val::Num(n)) => fmt_num(*n),
                Some(v) => fmt_val(v).replace('|', "/"),
            },
        }
    };
    let mut out = String::new();
    let mut rest = sheet.template.as_str();
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        if let Some(end) = after.find("}}") {
            out.push_str(&resolve(after[..end].trim()));
            rest = &after[end + 2..];
        } else {
            out.push_str(&rest[start..]);
            rest = "";
        }
    }
    out.push_str(rest);
    out
}

pub fn default_template(sheet: &Sheet) -> String {
    let mut s = format!("# {} – Steuerjahr {{{{Jahr}}}}\n\n_{}_\n\n", sheet.short, sheet.title);
    for r in &sheet.rows {
        s.push_str(&format!("## Zeile {} · {}\n\n", r.line, r.title));
        s.push_str("| Beschreibung | Wert |\n|---|---:|\n");
        for f in &r.fields {
            s.push_str(&format!(
                "| {{{{{n}:beschreibung}}}} | **{{{{{n}}}}}** |\n",
                n = f.name
            ));
        }
        s.push('\n');
    }
    s.push_str("## Notizen\n\n{{Notizen}}\n");
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbers() {
        assert_eq!(parse_num("1.234,56"), Some(1234.56));
        assert_eq!(parse_num("1234.5"), Some(1234.5));
        assert_eq!(parse_num("45.000"), Some(45000.0));
        assert_eq!(parse_num("12 €"), Some(12.0));
        assert_eq!(fmt_num(1234567.5), "1.234.567,50");
        assert_eq!(fmt_num(45000.0), "45.000");
        assert!(valid_date("29.02.2024"));
        assert!(!valid_date("29.02.2025"));
    }
}
