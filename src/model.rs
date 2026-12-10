use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Course {
    pub id: u64,
    pub shortname: String,
    pub fullname: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub is_favourite: bool,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub progress: Option<f64>,
    #[serde(default)]
    pub format: Option<String>,
    #[serde(default)]
    pub startdate: Option<i64>,
    #[serde(default)]
    pub enddate: Option<i64>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Section {
    pub id: u64,
    pub section_num: u32,
    pub name: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub modules: Vec<Module>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ModuleKind {
    Resource,
    Folder,
    Url,
    Page,
    Label,
    Forum,
    Assign,
    Other(String),
}

impl ModuleKind {
    #[allow(dead_code)]
    pub fn from_modname(modname: &str) -> Self {
        match modname {
            "resource" => Self::Resource,
            "folder" => Self::Folder,
            "url" => Self::Url,
            "page" => Self::Page,
            "label" => Self::Label,
            "forum" => Self::Forum,
            "assign" => Self::Assign,
            other => Self::Other(other.to_owned()),
        }
    }

    pub fn badge(&self) -> &str {
        match self {
            Self::Resource => "FILE",
            Self::Folder => "DIR ",
            Self::Url => "LINK",
            Self::Page => "PAGE",
            Self::Label => "NOTE",
            Self::Forum => "NEWS",
            Self::Assign => "TASK",
            Self::Other(_) => "ITEM",
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ModuleFile {
    pub filename: String,
    #[serde(default)]
    pub filepath: String,
    #[serde(default)]
    pub filesize: u64,
    #[serde(default)]
    pub fileurl: String,
    #[serde(default)]
    pub timemodified: Option<i64>,
    #[serde(default)]
    pub mimetype: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Module {
    pub id: u64,
    #[serde(default)]
    pub instance: Option<u64>,
    pub name: String,
    pub kind: ModuleKind,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub contents: Vec<ModuleFile>,
    #[serde(default)]
    pub page_content: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ForumDiscussion {
    pub id: u64,
    pub subject: String,
    pub author: String,
    pub modified: i64,
    pub num_replies: u32,
    pub pinned: bool,
    pub message: String,
    #[serde(default)]
    pub attachments: Vec<ModuleFile>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ForumPost {
    pub id: u64,
    pub subject: String,
    pub author: String,
    pub created: i64,
    pub message: String,
    #[serde(default)]
    pub attachments: Vec<ModuleFile>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct AssignmentDetails {
    pub id: u64,
    pub cmid: u64,
    pub name: String,
    pub intro: String,
    pub due_date: Option<i64>,
    pub cutoff_date: Option<i64>,
    pub submission_status: Option<String>,
    pub grading_status: Option<String>,
    pub grade: Option<String>,
    #[serde(default)]
    pub intro_attachments: Vec<ModuleFile>,
    #[serde(default)]
    pub submission_files: Vec<ModuleFile>,
}

impl Module {
    pub fn badge(&self) -> &str {
        if self.kind == ModuleKind::Resource
            && let Some(first) = self.contents.first()
        {
            let lower = first.filename.to_ascii_lowercase();
            if lower.ends_with(".pdf") {
                return "PDF ";
            }
            if lower.ends_with(".png")
                || lower.ends_with(".jpg")
                || lower.ends_with(".jpeg")
                || lower.ends_with(".webp")
            {
                return "IMG ";
            }
            if lower.ends_with(".zip")
                || lower.ends_with(".tar.gz")
                || lower.ends_with(".tgz")
                || lower.ends_with(".7z")
            {
                return "ZIP ";
            }
            if lower.ends_with(".pptx") || lower.ends_with(".ppt") || lower.ends_with(".key") {
                return "SLID";
            }
        }
        self.kind.badge()
    }
}

pub fn format_bytes(bytes: u64) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = KIB * 1024.0;
    const GIB: f64 = MIB * 1024.0;

    let value = bytes as f64;
    if value >= GIB {
        format!("{:.1} GiB", value / GIB)
    } else if value >= MIB {
        format!("{:.1} MiB", value / MIB)
    } else if value >= KIB {
        format!("{:.0} KiB", value / KIB)
    } else {
        format!("{bytes} B")
    }
}
