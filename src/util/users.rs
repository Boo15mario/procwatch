use std::collections::HashMap;
use std::sync::Mutex;

static USER_CACHE: Mutex<Option<HashMap<u32, String>>> = Mutex::new(None);

/// Look up a username for a given UID, with caching.
pub fn username_for_uid(uid: u32) -> String {
    let mut cache = USER_CACHE.lock().unwrap();
    let map = cache.get_or_insert_with(HashMap::new);

    if let Some(name) = map.get(&uid) {
        return name.clone();
    }

    let name = match nix::unistd::User::from_uid(nix::unistd::Uid::from_raw(uid)) {
        Ok(Some(user)) => user.name,
        _ => uid.to_string(),
    };
    map.insert(uid, name.clone());
    name
}
