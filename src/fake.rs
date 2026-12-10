use std::collections::BTreeMap;

use crate::model::{
    AssignmentDetails, Course, ForumDiscussion, ForumPost, Module, ModuleFile, ModuleKind, Section,
};

pub struct DemoData {
    pub site_name: String,
    pub user_fullname: String,
    pub courses: Vec<Course>,
    pub sections: BTreeMap<u64, Vec<Section>>,
    pub forum_discussions: BTreeMap<u64, Vec<ForumDiscussion>>,
    pub discussion_posts: BTreeMap<u64, Vec<ForumPost>>,
    pub assignments: BTreeMap<u64, AssignmentDetails>,
}

pub fn demo_data() -> DemoData {
    let courses = vec![
        Course {
            id: 101,
            shortname: "AiSD-2026Z".into(),
            fullname: "Algorithms and Data Structures".into(),
            summary:
                "Divide and conquer, dynamic programming, graph algorithms, amortized analysis."
                    .into(),
            is_favourite: true,
            hidden: false,
            progress: Some(72.0),
            format: Some("weeks".into()),
            startdate: None,
            enddate: None,
        },
        Course {
            id: 102,
            shortname: "SO-2026Z".into(),
            fullname: "Operating Systems".into(),
            summary: "Processes, virtual memory, scheduling, filesystems, and POSIX concurrency."
                .into(),
            is_favourite: true,
            hidden: false,
            progress: Some(55.0),
            format: None,
            startdate: None,
            enddate: None,
        },
        Course {
            id: 103,
            shortname: "PF-2025/26L".into(),
            fullname: "Functional Programming (25/26)".into(),
            summary: "OCaml, algebraic data types, type inference, monads, and laziness.".into(),
            is_favourite: false,
            hidden: false,
            progress: Some(40.0),
            format: None,
            startdate: None,
            enddate: None,
        },
        Course {
            id: 104,
            shortname: "SK-2025/2026Z".into(),
            fullname: "Computer Networks 2025/2026".into(),
            summary: "TCP/IP, routing protocols, DNS, TLS, and socket programming.".into(),
            is_favourite: false,
            hidden: false,
            progress: None,
            format: None,
            startdate: None,
            enddate: None,
        },
    ];

    let mut sections = BTreeMap::new();

    sections.insert(
        101,
        vec![
            Section {
                id: 1010,
                section_num: 0,
                name: "General".into(),
                summary: "Course syllabus, grading rules, and announcements.".into(),
                modules: vec![
                    Module {
                        id: 10101,
                        instance: Some(1),
                        name: "Announcements".into(),
                        kind: ModuleKind::Forum,
                        description: Some(
                            "Official course announcements. Check before every lab session.".into(),
                        ),
                        url: Some("https://skos.ii.uni.wroc.pl/mod/forum/view.php?id=10101".into()),
                        contents: vec![],
                        page_content: Some(
                            "• [Dec 08] Lab 6 deadline extended to Sunday 23:59.\n• [Dec 01] Midterm grades have been published.\n• [Oct 05] Welcome to Algorithms & Data Structures!"
                                .into(),
                        ),
                    },
                    Module {
                        id: 10102,
                        instance: Some(2),
                        name: "Course Syllabus & Grading Rules".into(),
                        kind: ModuleKind::Page,
                        description: None,
                        url: Some("https://skos.ii.uni.wroc.pl/mod/page/view.php?id=10102".into()),
                        contents: vec![],
                        page_content: Some(
                            "Grading breakdown:\n\n  • 6 programming assignments: 60%\n  • Weekly problem sets: 15%\n  • Final written exam: 25%\n\nYou need at least 50% on both programming assignments and the final exam to pass."
                                .into(),
                        ),
                    },
                ],
            },
            Section {
                id: 1011,
                section_num: 1,
                name: "30 November - 6 December — Asymptotics & Divide and Conquer".into(),
                summary: String::new(),
                modules: vec![
                    Module {
                        id: 10111,
                        instance: Some(10),
                        name: "Lecture 01 — Master Theorem & Recurrences".into(),
                        kind: ModuleKind::Resource,
                        description: Some("Annotated lecture slides.".into()),
                        url: None,
                        contents: vec![ModuleFile {
                            filename: "lecture01_master_theorem.pdf".into(),
                            filepath: "/".into(),
                            filesize: 1_842_110,
                            fileurl: "https://skos.ii.uni.wroc.pl/webservice/pluginfile.php/10111/lecture01_master_theorem.pdf".into(),
                            timemodified: Some(1_760_000_000),
                            mimetype: Some("application/pdf".into()),
                        }],
                        page_content: None,
                    },
                    Module {
                        id: 10112,
                        instance: Some(11),
                        name: "Problem Set 1 — Solutions & Examples".into(),
                        kind: ModuleKind::Folder,
                        description: Some("Reference code and worked examples.".into()),
                        url: None,
                        contents: vec![
                            ModuleFile {
                                filename: "ps01_tasks.pdf".into(),
                                filepath: "/".into(),
                                filesize: 312_400,
                                fileurl: "https://skos.ii.uni.wroc.pl/webservice/pluginfile.php/10112/ps01_tasks.pdf".into(),
                                timemodified: Some(1_760_080_000),
                                mimetype: Some("application/pdf".into()),
                            },
                            ModuleFile {
                                filename: "karatsuba.rs".into(),
                                filepath: "/code/".into(),
                                filesize: 4_820,
                                fileurl: "https://skos.ii.uni.wroc.pl/webservice/pluginfile.php/10112/karatsuba.rs".into(),
                                timemodified: Some(1_760_080_100),
                                mimetype: Some("text/plain".into()),
                            },
                            ModuleFile {
                                filename: "recursion_tree.png".into(),
                                filepath: "/diagrams/".into(),
                                filesize: 198_500,
                                fileurl: "https://skos.ii.uni.wroc.pl/webservice/pluginfile.php/10112/recursion_tree.png".into(),
                                timemodified: Some(1_760_080_200),
                                mimetype: Some("image/png".into()),
                            },
                        ],
                        page_content: None,
                    },
                    Module {
                        id: 10113,
                        instance: Some(12),
                        name: "Visualgo — Sorting & Trees".into(),
                        kind: ModuleKind::Url,
                        description: Some("Interactive algorithm visualizations.".into()),
                        url: Some("https://visualgo.net/en".into()),
                        contents: vec![],
                        page_content: None,
                    },
                ],
            },
            Section {
                id: 1012,
                section_num: 2,
                name: "7 December - 13 December — Dynamic Programming".into(),
                summary: String::new(),
                modules: vec![
                    Module {
                        id: 10121,
                        instance: Some(20),
                        name: "Lecture 02 — Knapsack, LCS & Edit Distance".into(),
                        kind: ModuleKind::Resource,
                        description: None,
                        url: None,
                        contents: vec![ModuleFile {
                            filename: "lecture02_dp.pdf".into(),
                            filepath: "/".into(),
                            filesize: 2_410_900,
                            fileurl: "https://skos.ii.uni.wroc.pl/webservice/pluginfile.php/10121/lecture02_dp.pdf".into(),
                            timemodified: Some(1_760_600_000),
                            mimetype: Some("application/pdf".into()),
                        }],
                        page_content: None,
                    },
                    Module {
                        id: 10122,
                        instance: Some(21),
                        name: "Lab 2 — Weighted Interval Scheduling".into(),
                        kind: ModuleKind::Assign,
                        description: Some(
                            "Implement an O(n log n) solver in C++ or Rust. Submit a single source file before Sunday 23:59."
                                .into(),
                        ),
                        url: Some("https://skos.ii.uni.wroc.pl/mod/assign/view.php?id=10122".into()),
                        contents: vec![ModuleFile {
                            filename: "lab02_spec.pdf".into(),
                            filepath: "/".into(),
                            filesize: 245_000,
                            fileurl: "https://skos.ii.uni.wroc.pl/webservice/pluginfile.php/10122/lab02_spec.pdf".into(),
                            timemodified: Some(1_760_600_500),
                            mimetype: Some("application/pdf".into()),
                        }],
                        page_content: None,
                    },
                ],
            },
        ],
    );

    sections.insert(
        102,
        vec![
            Section {
                id: 1020,
                section_num: 0,
                name: "General".into(),
                summary: "POSIX lab instructions and Git workflow.".into(),
                modules: vec![
                    Module {
                        id: 10201,
                        instance: Some(30),
                        name: "Course News & Deadlines".into(),
                        kind: ModuleKind::Forum,
                        description: Some("Lab updates and errata.".into()),
                        url: None,
                        contents: vec![],
                        page_content: Some(
                            "• [Dec 09] Shell lab test harness updated (pull latest main).\n• [Nov 22] Office hours moved to room 108."
                                .into(),
                        ),
                    },
                    Module {
                        id: 10202,
                        instance: Some(31),
                        name: "Linux Kernel & POSIX Man Pages".into(),
                        kind: ModuleKind::Url,
                        description: Some("Online manual reference.".into()),
                        url: Some("https://man7.org/linux/man-pages/".into()),
                        contents: vec![],
                        page_content: None,
                    },
                ],
            },
            Section {
                id: 1021,
                section_num: 1,
                name: "Processes, Signals & Virtual Memory".into(),
                summary: String::new(),
                modules: vec![
                    Module {
                        id: 10211,
                        instance: Some(32),
                        name: "Slides — fork, execve, waitpid & Signals".into(),
                        kind: ModuleKind::Resource,
                        description: None,
                        url: None,
                        contents: vec![ModuleFile {
                            filename: "so_03_processes.pdf".into(),
                            filepath: "/".into(),
                            filesize: 3_120_000,
                            fileurl: "https://skos.ii.uni.wroc.pl/webservice/pluginfile.php/10211/so_03_processes.pdf".into(),
                            timemodified: Some(1_761_000_000),
                            mimetype: Some("application/pdf".into()),
                        }],
                        page_content: None,
                    },
                    Module {
                        id: 10212,
                        instance: Some(33),
                        name: "Project — Mini POSIX Shell".into(),
                        kind: ModuleKind::Assign,
                        description: Some(
                            "Build a job-control shell supporting pipelines, redirection, Ctrl-C/Ctrl-Z, and fg/bg builtins."
                                .into(),
                        ),
                        url: None,
                        contents: vec![ModuleFile {
                            filename: "shell_starter.tar.gz".into(),
                            filepath: "/".into(),
                            filesize: 64_512,
                            fileurl: "https://skos.ii.uni.wroc.pl/webservice/pluginfile.php/10212/shell_starter.tar.gz".into(),
                            timemodified: Some(1_761_100_000),
                            mimetype: Some("application/gzip".into()),
                        }],
                        page_content: None,
                    },
                ],
            },
        ],
    );

    // Course 103 intentionally has NO forums/announcements to reflect courses without any.
    sections.insert(
        103,
        vec![Section {
            id: 1030,
            section_num: 1,
            name: "OCaml Basics & Algebraic Data Types".into(),
            summary: String::new(),
            modules: vec![
                Module {
                    id: 10301,
                    instance: Some(40),
                    name: "Lecture 01 — Pattern Matching & Higher-Order Functions".into(),
                    kind: ModuleKind::Resource,
                    description: None,
                    url: None,
                    contents: vec![ModuleFile {
                        filename: "pf_01_ocaml.pdf".into(),
                        filepath: "/".into(),
                        filesize: 940_000,
                        fileurl: "https://skos.ii.uni.wroc.pl/webservice/pluginfile.php/10301/pf_01_ocaml.pdf".into(),
                        timemodified: Some(1_761_200_000),
                        mimetype: Some("application/pdf".into()),
                    }],
                    page_content: None,
                },
                Module {
                    id: 10302,
                    instance: Some(41),
                    name: "Environment Setup (opam + dune)".into(),
                    kind: ModuleKind::Page,
                    description: None,
                    url: None,
                    contents: vec![],
                    page_content: Some(
                        "Install OCaml 5.2 via opam:\n\n  opam init\n  opam switch create 5.2.0\n  opam install dune utop ocaml-lsp-server\n\nRun `dune test` inside each lab repository to check your solutions."
                            .into(),
                    ),
                },
            ],
        }],
    );

    sections.insert(
        104,
        vec![Section {
            id: 1040,
            section_num: 1,
            name: "Transport Layer & Routing".into(),
            summary: String::new(),
            modules: vec![Module {
                id: 10401,
                instance: Some(50),
                name: "Wireshark Lab Packet Captures".into(),
                kind: ModuleKind::Folder,
                description: Some("Sample pcapng captures for TCP congestion control.".into()),
                url: None,
                contents: vec![
                    ModuleFile {
                        filename: "tcp_cubic.pcapng".into(),
                        filepath: "/".into(),
                        filesize: 4_520_100,
                        fileurl: "https://skos.ii.uni.wroc.pl/webservice/pluginfile.php/10401/tcp_cubic.pcapng".into(),
                        timemodified: Some(1_761_400_000),
                        mimetype: Some("application/octet-stream".into()),
                    },
                    ModuleFile {
                        filename: "dns_lookup.pcapng".into(),
                        filepath: "/".into(),
                        filesize: 128_400,
                        fileurl: "https://skos.ii.uni.wroc.pl/webservice/pluginfile.php/10401/dns_lookup.pcapng".into(),
                        timemodified: Some(1_761_400_100),
                        mimetype: Some("application/octet-stream".into()),
                    },
                ],
                page_content: None,
            }],
        }],
    );

    let mut forum_discussions = BTreeMap::new();
    forum_discussions.insert(
        10101,
        vec![
            ForumDiscussion {
                id: 9001,
                subject: "Lab 6 deadline extended to Sunday 23:59".into(),
                author: "Prof. Jan Kowalski".into(),
                modified: 1_796_740_000,
                num_replies: 1,
                pinned: true,
                message: "Due to the university server maintenance on Friday evening, Lab 6 submissions are extended to Sunday 23:59.".into(),
                attachments: vec![],
            },
            ForumDiscussion {
                id: 9002,
                subject: "Midterm grades published".into(),
                author: "Prof. Jan Kowalski".into(),
                modified: 1_796_120_000,
                num_replies: 0,
                pinned: false,
                message: "Midterm results are now available in the gradebook. Review session is Thursday 14:00 in room 141.".into(),
                attachments: vec![],
            },
        ],
    );
    forum_discussions.insert(
        10201,
        vec![ForumDiscussion {
            id: 9003,
            subject: "Shell lab test harness updated".into(),
            author: "Dr. Anna Nowak".into(),
            modified: 1_796_820_000,
            num_replies: 0,
            pinned: true,
            message: "Please pull the latest `main` branch of the test harness to pick up the SIGCHLD race fix.".into(),
            attachments: vec![],
        }],
    );

    let mut discussion_posts = BTreeMap::new();
    discussion_posts.insert(
        9001,
        vec![
            ForumPost {
                id: 9101,
                subject: "Lab 6 deadline extended to Sunday 23:59".into(),
                author: "Prof. Jan Kowalski".into(),
                created: 1_796_740_000,
                message: "Due to the university server maintenance on Friday evening, Lab 6 submissions are extended to Sunday 23:59.\n\nNo late penalty will be applied for weekend uploads.".into(),
                attachments: vec![],
            },
            ForumPost {
                id: 9102,
                subject: "Re: Lab 6 deadline extended to Sunday 23:59".into(),
                author: "Teaching Assistant".into(),
                created: 1_796_746_400,
                message: "Extra office hours will also be held on Saturday 11:00–13:00 on Discord.".into(),
                attachments: vec![],
            },
        ],
    );
    discussion_posts.insert(
        9002,
        vec![ForumPost {
            id: 9103,
            subject: "Midterm grades published".into(),
            author: "Prof. Jan Kowalski".into(),
            created: 1_796_120_000,
            message: "Midterm results are now available in the gradebook. Review session is Thursday 14:00 in room 141.".into(),
            attachments: vec![],
        }],
    );
    discussion_posts.insert(
        9003,
        vec![ForumPost {
            id: 9104,
            subject: "Shell lab test harness updated".into(),
            author: "Dr. Anna Nowak".into(),
            created: 1_796_820_000,
            message: "Please pull the latest `main` branch of the test harness to pick up the SIGCHLD race fix.".into(),
            attachments: vec![],
        }],
    );

    let mut assignments = BTreeMap::new();
    assignments.insert(
        10122,
        AssignmentDetails {
            id: 21,
            cmid: 10122,
            name: "Lab 2 — Weighted Interval Scheduling".into(),
            intro: "Implement an O(n log n) solver in C++ or Rust.\n\n• Read N intervals (start, end, weight) from stdin.\n• Output the maximum achievable total weight.\n• Submit a single source file before the deadline.".into(),
            due_date: Some(1_797_202_740),
            cutoff_date: None,
            submission_status: Some("submitted".into()),
            grading_status: Some("graded".into()),
            grade: Some("10.0 / 10.0".into()),
            intro_attachments: vec![ModuleFile {
                filename: "lab02_spec.pdf".into(),
                filepath: "/".into(),
                filesize: 245_000,
                fileurl: "https://skos.ii.uni.wroc.pl/webservice/pluginfile.php/10122/lab02_spec.pdf".into(),
                timemodified: Some(1_760_600_500),
                mimetype: Some("application/pdf".into()),
            }],
            submission_files: vec![ModuleFile {
                filename: "weighted_intervals.rs".into(),
                filepath: "/".into(),
                filesize: 3_420,
                fileurl: "https://skos.ii.uni.wroc.pl/webservice/pluginfile.php/10122/weighted_intervals.rs".into(),
                timemodified: Some(1_760_680_000),
                mimetype: Some("text/plain".into()),
            }],
        },
    );
    assignments.insert(
        10212,
        AssignmentDetails {
            id: 33,
            cmid: 10212,
            name: "Project — Mini POSIX Shell".into(),
            intro: "Build a job-control shell supporting pipelines, redirection, Ctrl-C/Ctrl-Z, and fg/bg builtins.".into(),
            due_date: Some(1_797_807_540),
            cutoff_date: None,
            submission_status: Some("new".into()),
            grading_status: Some("notgraded".into()),
            grade: None,
            intro_attachments: vec![ModuleFile {
                filename: "shell_starter.tar.gz".into(),
                filepath: "/".into(),
                filesize: 64_512,
                fileurl: "https://skos.ii.uni.wroc.pl/webservice/pluginfile.php/10212/shell_starter.tar.gz".into(),
                timemodified: Some(1_761_100_000),
                mimetype: Some("application/gzip".into()),
            }],
            submission_files: vec![],
        },
    );

    DemoData {
        site_name: "SKOS Demo Moodle".into(),
        user_fullname: "Demo Student".into(),
        courses,
        sections,
        forum_discussions,
        discussion_posts,
        assignments,
    }
}
