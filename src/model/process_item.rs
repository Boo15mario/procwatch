use gtk4::glib;
use gtk4::prelude::*;
use gtk4::subclass::prelude::*;
use std::cell::{Cell, RefCell};

mod imp {
    use super::*;

    #[derive(Debug, Default)]
    pub struct ProcessItem {
        pub pid: Cell<i32>,
        pub ppid: Cell<i32>,
        pub name: RefCell<String>,
        pub user: RefCell<String>,
        pub status: RefCell<String>,
        pub status_char: Cell<u32>,
        pub cpu_percent: Cell<f64>,
        pub cpu_time: Cell<u64>,
        pub memory_bytes: Cell<u64>,
        pub virtual_memory: Cell<u64>,
        pub resident_memory: Cell<u64>,
        pub writable_memory: Cell<u64>,
        pub shared_memory: Cell<u64>,
        pub nice: Cell<i64>,
        pub priority: Cell<i64>,
        pub command_line: RefCell<String>,
        pub start_time: Cell<u64>,
        pub wchan: RefCell<String>,
        pub cgroup: RefCell<String>,
        pub unit: RefCell<String>,
        pub session: Cell<i32>,
        pub seat: RefCell<String>,
        pub owner: RefCell<String>,
        pub security_context: RefCell<String>,
        pub disk_read_total: Cell<u64>,
        pub disk_write_total: Cell<u64>,
        pub disk_read_rate: Cell<f64>,
        pub disk_write_rate: Cell<f64>,
        pub uid: Cell<u32>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for ProcessItem {
        const NAME: &'static str = "ProcwatchProcessItem";
        type Type = super::ProcessItem;
    }

    impl ObjectImpl for ProcessItem {
        fn properties() -> &'static [glib::ParamSpec] {
            use std::sync::OnceLock;
            static PROPERTIES: OnceLock<Vec<glib::ParamSpec>> = OnceLock::new();
            PROPERTIES.get_or_init(|| {
                vec![
                    glib::ParamSpecInt::builder("pid").read_only().build(),
                    glib::ParamSpecInt::builder("ppid").read_only().build(),
                    glib::ParamSpecString::builder("name").read_only().build(),
                    glib::ParamSpecString::builder("user").read_only().build(),
                    glib::ParamSpecString::builder("status").read_only().build(),
                    glib::ParamSpecDouble::builder("cpu-percent").read_only().build(),
                    glib::ParamSpecUInt64::builder("cpu-time").read_only().build(),
                    glib::ParamSpecUInt64::builder("memory-bytes").read_only().build(),
                    glib::ParamSpecUInt64::builder("virtual-memory").read_only().build(),
                    glib::ParamSpecUInt64::builder("resident-memory").read_only().build(),
                    glib::ParamSpecUInt64::builder("writable-memory").read_only().build(),
                    glib::ParamSpecUInt64::builder("shared-memory").read_only().build(),
                    glib::ParamSpecInt64::builder("nice").read_only().build(),
                    glib::ParamSpecInt64::builder("priority").read_only().build(),
                    glib::ParamSpecString::builder("command-line").read_only().build(),
                    glib::ParamSpecUInt64::builder("start-time").read_only().build(),
                    glib::ParamSpecString::builder("wchan").read_only().build(),
                    glib::ParamSpecString::builder("cgroup").read_only().build(),
                    glib::ParamSpecString::builder("unit-name").read_only().build(),
                    glib::ParamSpecInt::builder("session-id").read_only().build(),
                    glib::ParamSpecString::builder("seat").read_only().build(),
                    glib::ParamSpecString::builder("owner-name").read_only().build(),
                    glib::ParamSpecString::builder("security-context").read_only().build(),
                    glib::ParamSpecUInt64::builder("disk-read-total").read_only().build(),
                    glib::ParamSpecUInt64::builder("disk-write-total").read_only().build(),
                    glib::ParamSpecDouble::builder("disk-read-rate").read_only().build(),
                    glib::ParamSpecDouble::builder("disk-write-rate").read_only().build(),
                ]
            })
        }

        fn property(&self, _id: usize, pspec: &glib::ParamSpec) -> glib::Value {
            match pspec.name() {
                "pid" => self.pid.get().to_value(),
                "ppid" => self.ppid.get().to_value(),
                "name" => self.name.borrow().to_value(),
                "user" => self.user.borrow().to_value(),
                "status" => self.status.borrow().to_value(),
                "cpu-percent" => self.cpu_percent.get().to_value(),
                "cpu-time" => self.cpu_time.get().to_value(),
                "memory-bytes" => self.memory_bytes.get().to_value(),
                "virtual-memory" => self.virtual_memory.get().to_value(),
                "resident-memory" => self.resident_memory.get().to_value(),
                "writable-memory" => self.writable_memory.get().to_value(),
                "shared-memory" => self.shared_memory.get().to_value(),
                "nice" => self.nice.get().to_value(),
                "priority" => self.priority.get().to_value(),
                "command-line" => self.command_line.borrow().to_value(),
                "start-time" => self.start_time.get().to_value(),
                "wchan" => self.wchan.borrow().to_value(),
                "cgroup" => self.cgroup.borrow().to_value(),
                "unit-name" => self.unit.borrow().to_value(),
                "session-id" => self.session.get().to_value(),
                "seat" => self.seat.borrow().to_value(),
                "owner-name" => self.owner.borrow().to_value(),
                "security-context" => self.security_context.borrow().to_value(),
                "disk-read-total" => self.disk_read_total.get().to_value(),
                "disk-write-total" => self.disk_write_total.get().to_value(),
                "disk-read-rate" => self.disk_read_rate.get().to_value(),
                "disk-write-rate" => self.disk_write_rate.get().to_value(),
                _ => unimplemented!(),
            }
        }
    }
}

glib::wrapper! {
    pub struct ProcessItem(ObjectSubclass<imp::ProcessItem>);
}

impl ProcessItem {
    pub fn new(info: &crate::collector::process::ProcessInfo) -> Self {
        let obj: Self = glib::Object::builder().build();
        obj.update(info);
        obj
    }

    pub fn update(&self, info: &crate::collector::process::ProcessInfo) {
        let imp = self.imp();
        imp.pid.set(info.pid);
        imp.ppid.set(info.ppid);
        imp.name.replace(info.name.clone());
        imp.user.replace(crate::util::users::username_for_uid(info.uid));
        imp.status.replace(crate::util::format::format_status_with_cpu(info.status, info.cpu_percent).to_string());
        imp.status_char.set(info.status as u32);
        imp.cpu_percent.set(info.cpu_percent);
        imp.cpu_time.set(info.cpu_time);
        imp.memory_bytes.set(info.memory_bytes);
        imp.virtual_memory.set(info.virtual_memory);
        imp.resident_memory.set(info.resident_memory);
        imp.writable_memory.set(info.writable_memory);
        imp.shared_memory.set(info.shared_memory);
        imp.nice.set(info.nice);
        imp.priority.set(info.priority);
        imp.command_line.replace(info.command_line.clone());
        imp.start_time.set(info.start_time);
        imp.wchan.replace(info.wchan.clone());
        imp.cgroup.replace(info.cgroup.clone());
        imp.unit.replace(info.unit.clone());
        imp.session.set(info.session);
        imp.seat.replace(info.seat.clone());
        imp.owner.replace(info.owner.clone());
        imp.security_context.replace(info.security_context.clone());
        imp.disk_read_total.set(info.disk_read_total);
        imp.disk_write_total.set(info.disk_write_total);
        imp.disk_read_rate.set(info.disk_read_rate);
        imp.disk_write_rate.set(info.disk_write_rate);
        imp.uid.set(info.uid);

        // Emit notify so ColumnView cell factories refresh displayed values.
        // We use "name" as a sentinel — all columns listen for this signal.
        self.notify("name");
    }

    pub fn pid(&self) -> i32 {
        self.imp().pid.get()
    }

    /// Process start time (field 22 of /proc/<pid>/stat, in clock
    /// ticks since boot). Together with the PID this identifies a
    /// specific process instance across PID reuse.
    pub fn start_time(&self) -> u64 {
        self.imp().start_time.get()
    }

    pub fn ppid(&self) -> i32 {
        self.imp().ppid.get()
    }

    pub fn name(&self) -> String {
        self.imp().name.borrow().clone()
    }

    pub fn uid(&self) -> u32 {
        self.imp().uid.get()
    }

    pub fn status_char(&self) -> char {
        char::from_u32(self.imp().status_char.get()).unwrap_or('?')
    }

    pub fn cpu_percent(&self) -> f64 {
        self.imp().cpu_percent.get()
    }

    pub fn memory_bytes(&self) -> u64 {
        self.imp().memory_bytes.get()
    }

    pub fn nice(&self) -> i64 {
        self.imp().nice.get()
    }
}

impl Default for ProcessItem {
    fn default() -> Self {
        glib::Object::builder().build()
    }
}
