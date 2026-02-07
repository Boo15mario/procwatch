use gtk4::glib;
use gtk4::prelude::*;
use gtk4::subclass::prelude::*;
use std::cell::{Cell, RefCell};

mod imp {
    use super::*;

    #[derive(Debug, Default)]
    pub struct FilesystemItem {
        pub device: RefCell<String>,
        pub mount_point: RefCell<String>,
        pub fs_type: RefCell<String>,
        pub subvolume: RefCell<String>,
        pub total: Cell<u64>,
        pub free: Cell<u64>,
        pub available: Cell<u64>,
        pub used: Cell<u64>,
        pub used_percent: Cell<f64>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for FilesystemItem {
        const NAME: &'static str = "ProcwatchFilesystemItem";
        type Type = super::FilesystemItem;
    }

    impl ObjectImpl for FilesystemItem {
        fn properties() -> &'static [glib::ParamSpec] {
            use std::sync::OnceLock;
            static PROPERTIES: OnceLock<Vec<glib::ParamSpec>> = OnceLock::new();
            PROPERTIES.get_or_init(|| {
                vec![
                    glib::ParamSpecString::builder("device").read_only().build(),
                    glib::ParamSpecString::builder("mount-point").read_only().build(),
                    glib::ParamSpecString::builder("fs-type").read_only().build(),
                    glib::ParamSpecString::builder("subvolume").read_only().build(),
                    glib::ParamSpecUInt64::builder("total").read_only().build(),
                    glib::ParamSpecUInt64::builder("free").read_only().build(),
                    glib::ParamSpecUInt64::builder("available").read_only().build(),
                    glib::ParamSpecUInt64::builder("used").read_only().build(),
                    glib::ParamSpecDouble::builder("used-percent").read_only().build(),
                ]
            })
        }

        fn property(&self, _id: usize, pspec: &glib::ParamSpec) -> glib::Value {
            match pspec.name() {
                "device" => self.device.borrow().to_value(),
                "mount-point" => self.mount_point.borrow().to_value(),
                "fs-type" => self.fs_type.borrow().to_value(),
                "subvolume" => self.subvolume.borrow().to_value(),
                "total" => self.total.get().to_value(),
                "free" => self.free.get().to_value(),
                "available" => self.available.get().to_value(),
                "used" => self.used.get().to_value(),
                "used-percent" => self.used_percent.get().to_value(),
                _ => unimplemented!(),
            }
        }
    }
}

glib::wrapper! {
    pub struct FilesystemItem(ObjectSubclass<imp::FilesystemItem>);
}

impl FilesystemItem {
    pub fn new(info: &crate::collector::filesystem::FilesystemInfo) -> Self {
        let obj: Self = glib::Object::builder().build();
        obj.update(info);
        obj
    }

    pub fn update(&self, info: &crate::collector::filesystem::FilesystemInfo) {
        let imp = self.imp();
        imp.device.replace(info.device.clone());
        imp.mount_point.replace(info.mount_point.clone());
        imp.fs_type.replace(info.fs_type.clone());
        imp.subvolume.replace(info.subvolume.clone());
        imp.total.set(info.total);
        imp.free.set(info.free);
        imp.available.set(info.available);
        imp.used.set(info.used);
        imp.used_percent.set(info.used_percent);
    }

    pub fn mount_point(&self) -> String {
        self.imp().mount_point.borrow().clone()
    }

    pub fn used_percent(&self) -> f64 {
        self.imp().used_percent.get()
    }
}

impl Default for FilesystemItem {
    fn default() -> Self {
        glib::Object::builder().build()
    }
}
