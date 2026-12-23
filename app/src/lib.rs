use leptos::prelude::*;
use leptos_router::{
    components::{Route, Router, Routes, A},
    path,
};

#[derive(Clone)]
struct Project {
    id: &'static str,
    name: &'static str,
    status: &'static str,
    progress: u8,
}

#[derive(Clone)]
struct Task {
    id: &'static str,
    title: &'static str,
    status: &'static str,
    project: &'static str,
}

fn projects() -> Vec<Project> {
    vec![
        Project {
            id: "web",
            name: "Website Redesign",
            status: "Active",
            progress: 68,
        },
        Project {
            id: "mobile",
            name: "Mobile App",
            status: "Active",
            progress: 42,
        },
        Project {
            id: "launch",
            name: "Product Launch",
            status: "At risk",
            progress: 81,
        },
        Project {
            id: "design",
            name: "Design System",
            status: "Active",
            progress: 56,
        },
    ]
}

fn tasks() -> Vec<Task> {
    vec![
        Task {
            id: "T-101",
            title: "Finalize homepage wireframes",
            status: "In progress",
            project: "Website Redesign",
        },
        Task {
            id: "T-102",
            title: "Review push notification states",
            status: "Review",
            project: "Mobile App",
        },
        Task {
            id: "T-103",
            title: "Publish launch checklist",
            status: "Todo",
            project: "Product Launch",
        },
        Task {
            id: "T-104",
            title: "Document spacing tokens",
            status: "In progress",
            project: "Design System",
        },
    ]
}

#[component]
fn Shell(children: Children) -> impl IntoView {
    view! {
        <div class="app-shell">
            <aside class="sidebar">
                <div class="brand"><span class="brandmark">"G"</span><b>"Gr8r Studio"</b></div>
                <nav class="sidenav">
                    <A href="/">"Home"</A>
                    <A href="/inbox">"Inbox"</A>
                    <A href="/my-tasks">"My tasks"</A>
                    <div class="navlabel">"Workspace"</div>
                    <A href="/projects">"Projects"</A>
                    <A href="/members">"Members"</A>
                    <A href="/calendar">"Calendar"</A>
                    <A href="/settings">"Settings"</A>
                </nav>
            </aside>
            <main class="main">
                <header class="topbar">
                    <span class="topbar-title">"Workspace"</span>
                    <div class="topbar-actions">
                        <button class="btn btn-secondary">"Search"</button>
                        <button class="btn btn-primary">"+ New task"</button>
                    </div>
                </header>
                <div class="route-content">{children()}</div>
            </main>
        </div>
    }
}

#[component]
fn home_page() -> impl IntoView {
    view! {
        <div class="page">
            <div class="ph"><div><h1>"Good morning, Tanjim"</h1><p>"Wednesday, December 23 · Here's what is happening across your workspace."</p></div></div>
            <div class="stats">
                <button class="stat"><span class="k">"Active projects"</span><span class="v">"4"</span></button>
                <button class="stat"><span class="k">"Open tasks"</span><span class="v">"18"</span></button>
                <button class="stat"><span class="k">"Completed"</span><span class="v">"7"</span></button>
                <button class="stat"><span class="k">"Overdue"</span><span class="v">"2"</span></button>
            </div>
            <div class="grid2">
                <section class="panel">
                    <div class="panel-h"><h2>"My tasks"</h2></div>
                    {tasks().into_iter().map(|task| view! {
                        <div class="task-row">
                            <span class="task-check"></span>
                            <div class="grow"><b>{task.title}</b><div class="muted">{task.project}</div></div>
                            <span class="badge">{task.status}</span>
                        </div>
                    }).collect_view()}
                </section>
                <section class="panel">
                    <div class="panel-h"><h2>"Project progress"</h2></div>
                    {projects().into_iter().map(|project| view! {
                        <div class="task-row">
                            <div class="grow"><b>{project.name}</b><div class="muted">{project.status}</div></div>
                            <span class="num">{project.progress}%</span>
                        </div>
                    }).collect_view()}
                </section>
            </div>
        </div>
    }
}

#[component]
fn tasks_page() -> impl IntoView {
    view! {
        <div class="page"><div class="ph"><h1>"My tasks"</h1></div>
            <section class="panel"><div class="panel-h"><h2>"All tasks"</h2></div>
                {tasks().into_iter().map(|task| view! {
                    <div class="task-row"><span class="task-check"></span>
                        <div class="grow"><b>{task.title}</b><div class="muted">{task.project}</div></div>
                        <span class="num">{task.id}</span>
                    </div>
                }).collect_view()}
            </section>
        </div>
    }
}

#[component]
fn projects_page() -> impl IntoView {
    view! {
        <div class="page"><div class="ph"><h1>"Projects"</h1></div>
            <div class="project-grid">
                {projects().into_iter().map(|project| view! {
                    <A href={format!("/projects/{}", project.id)} attr:class="panel project-card">
                        <div class="panel-h"><h2>{project.name}</h2><span class="badge">{project.status}</span></div>
                        <div class="panel-b"><div class="progress"><span style={format!("width:{}%", project.progress)}></span></div>
                            <div class="muted" style="margin-top:12px">{project.progress}% complete</div>
                        </div>
                    </A>
                }).collect_view()}
            </div>
        </div>
    }
}

#[component]
fn Placeholder(title: &'static str) -> impl IntoView {
    view! {
        <div class="page"><div class="ph"><h1>{title}</h1></div>
            <section class="panel"><div class="empty-state"><h2>{format!("{title} is ready")}</h2><p>"This workspace view is implemented in Rust."</p></div></section>
        </div>
    }
}

#[component]
pub fn App() -> impl IntoView {
    view! {
        <Router>
            <Shell>
                <Routes fallback=|| view! { <Placeholder title="Page not found"/> }>
                    <Route path=path!("/") view=HomePage/>
                    <Route path=path!("/my-tasks") view=TasksPage/>
                    <Route path=path!("/projects") view=ProjectsPage/>
                    <Route path=path!("/projects/:id") view=|| view! { <Placeholder title="Project"/> }/>
                    <Route path=path!("/inbox") view=|| view! { <Placeholder title="Inbox"/> }/>
                    <Route path=path!("/members") view=|| view! { <Placeholder title="Members"/> }/>
                    <Route path=path!("/calendar") view=|| view! { <Placeholder title="Calendar"/> }/>
                    <Route path=path!("/settings") view=|| view! { <Placeholder title="Settings"/> }/>
                </Routes>
            </Shell>
        </Router>
    }
}

#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}
