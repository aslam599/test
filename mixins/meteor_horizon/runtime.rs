//! Meteor Horizon (format native lama / horizon-mixins): logika murni +
//! setting + state. File ini juga library standalone (Cargo.toml root),
//! jadi tidak boleh menyentuh tipe game. Glue ke `Game` ada di glue.rs.
//!
//! Lima modul: Hitboxes, Attribute Swap, Better Tooltips, Freecam,
//! Inventory Tweaks. Setting disimpan per-key lewat
//! `native_setting`/`native_set_setting` (folder data mod), diedit dari
//! Options > Mods > Meteor Horizon (tombol-tombol, klik = ganti nilai).

use std::cell::RefCell;

pub const ID: &str = "meteor_horizon";
pub const NAME: &str = "Meteor Horizon";
pub const VERSION: &str = "0.2.0";
pub const DESCRIPTION: &str =
    "Hitboxes, Attribute Swap, Better Tooltips, Freecam, Inventory Tweaks (Meteor Client style).";

// ---------------------------------------------------------------- settings

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Toggle,
    /// Pilihan dari daftar label.
    Choice(&'static [&'static str]),
    /// Angka: (min, max, step) dalam satuan x100 biar integer.
    Range(i64, i64, i64),
}

pub struct Setting {
    pub key: &'static str,
    pub label: &'static str,
    pub kind: Kind,
    /// Nilai default sebagai teks yang disimpan.
    pub default: &'static str,
}

pub const SETTINGS: &[Setting] = &[
    Setting { key: "hitboxes_enabled", label: "Hitboxes", kind: Kind::Toggle, default: "true" },
    Setting { key: "hitboxes_expand", label: "Hitboxes expand", kind: Kind::Range(0, 100, 5), default: "10" },
    Setting { key: "hitboxes_targets", label: "Hitboxes target", kind: Kind::Choice(&["Players", "All living"]), default: "0" },
    Setting { key: "hitboxes_only_on_weapon", label: "Hitboxes cuma pas pegang senjata", kind: Kind::Toggle, default: "false" },
    Setting { key: "swap_enabled", label: "Attribute Swap", kind: Kind::Toggle, default: "true" },
    Setting { key: "swap_mode", label: "Swap mode", kind: Kind::Choice(&["Simple", "Smart"]), default: "0" },
    Setting { key: "swap_target_slot", label: "Swap ke slot", kind: Kind::Range(100, 900, 100), default: "200" },
    Setting { key: "swap_on_miss", label: "Swap on miss", kind: Kind::Toggle, default: "false" },
    Setting { key: "swap_back", label: "Swap back", kind: Kind::Toggle, default: "true" },
    Setting { key: "swap_back_delay", label: "Swap back delay (tick)", kind: Kind::Range(0, 2000, 100), default: "100" },
    Setting { key: "swap_durability_saver", label: "Smart: durability saver", kind: Kind::Toggle, default: "false" },
    Setting { key: "tooltips_enabled", label: "Better Tooltips", kind: Kind::Toggle, default: "true" },
    Setting { key: "tooltips_container_preview", label: "Tooltip isi shulker/bundle", kind: Kind::Toggle, default: "true" },
    Setting { key: "tooltips_max_lines", label: "Tooltip max baris isi", kind: Kind::Range(100, 2700, 100), default: "900" },
    Setting { key: "tooltips_food", label: "Tooltip info food", kind: Kind::Toggle, default: "true" },
    Setting { key: "tooltips_durability", label: "Tooltip durability angka", kind: Kind::Toggle, default: "true" },
    Setting { key: "tooltips_item_id", label: "Tooltip item id", kind: Kind::Toggle, default: "false" },
    Setting { key: "freecam_speed", label: "Freecam speed", kind: Kind::Range(10, 500, 10), default: "100" },
    Setting { key: "freecam_toggle_on_damage", label: "Freecam mati kalau kena damage", kind: Kind::Toggle, default: "true" },
    Setting { key: "inv_enabled", label: "Inventory Tweaks", kind: Kind::Toggle, default: "true" },
    Setting { key: "inv_sorting", label: "Inventory sorting (keybind)", kind: Kind::Toggle, default: "true" },
    Setting { key: "inv_mouse_drag", label: "Shift+drag quick-move", kind: Kind::Toggle, default: "true" },
    Setting { key: "inv_steal_dump", label: "Steal/Dump (keybind)", kind: Kind::Toggle, default: "true" },
    Setting { key: "inv_delay", label: "Inventory delay (tick)", kind: Kind::Range(0, 2000, 100), default: "0" },
];

pub fn setting(key: &str) -> Option<&'static Setting> {
    SETTINGS.iter().find(|s| s.key == key)
}

/// Nilai berikutnya saat tombol setting diklik.
pub fn next_value(s: &Setting, current: &str) -> String {
    match s.kind {
        Kind::Toggle => {
            if current == "true" { "false".into() } else { "true".into() }
        }
        Kind::Choice(options) => {
            let i: usize = current.parse().unwrap_or(0);
            ((i + 1) % options.len()).to_string()
        }
        Kind::Range(min, max, step) => {
            let v: i64 = current.parse().unwrap_or(min);
            let next = v + step;
            if next > max { min.to_string() } else { next.to_string() }
        }
    }
}

/// Label tombol setting: "Hitboxes: ON", "Swap ke slot: 2", ...
pub fn button_label(s: &Setting, current: &str) -> String {
    let value = match s.kind {
        Kind::Toggle => {
            if current == "true" { "ON".to_string() } else { "OFF".to_string() }
        }
        Kind::Choice(options) => {
            let i: usize = current.parse().unwrap_or(0);
            options.get(i).unwrap_or(&options[0]).to_string()
        }
        Kind::Range(..) => {
            let v: i64 = current.parse().unwrap_or(0);
            if v % 100 == 0 {
                (v / 100).to_string()
            } else {
                format!("{:.2}", v as f64 / 100.0)
            }
        }
    };
    format!("{}: {}", s.label, value)
}

// ---------------------------------------------------------------- keybinds

/// (name, label) — default belum terikat, bind di Options > Mods.
pub const KEYS: &[(&str, &str)] = &[
    ("toggle_hitboxes", "Toggle Hitboxes"),
    ("toggle_attribute_swap", "Toggle Attribute Swap"),
    ("toggle_better_tooltips", "Toggle Better Tooltips"),
    ("toggle_freecam", "Toggle Freecam"),
    ("inventory_sort", "Inventory Sort"),
    ("inventory_steal", "Inventory Steal"),
    ("inventory_dump", "Inventory Dump"),
];

// ---------------------------------------------------------------- state

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InvAction {
    Sort,
    Steal,
    Dump,
}

#[derive(Clone, Copy, Debug)]
pub struct Freecam {
    pub pos: [f64; 3],
    pub yaw: f32,
    pub pitch: f32,
    /// Yaw/pitch player saat freecam nyala; mouse memutar kamera, player
    /// dikembalikan ke arah ini tiap tick.
    pub player_yaw: f32,
    pub player_pitch: f32,
}

#[derive(Default)]
pub struct State {
    pub freecam: Option<Freecam>,
    /// (slot asal, sisa tick) swap-back Attribute Swap.
    pub swap_back: Option<(usize, u32)>,
    /// Aksi inventory menunggu delay.
    pub pending_inv: Option<(InvAction, u32)>,
    /// Shift+drag quick-move sedang jalan + slot yang sudah dilewati.
    pub dragging_shift: bool,
    pub drag_visited: Vec<usize>,
    /// Slot quick-move dari drag, dieksekusi di tick berikutnya.
    pub queued_quick_move: Vec<usize>,
}

thread_local! {
    pub static STATE: RefCell<State> = const { RefCell::new(State {
        freecam: None,
        swap_back: None,
        pending_inv: None,
        dragging_shift: false,
        drag_visited: Vec::new(),
        queued_quick_move: Vec::new(),
    }) };
}

pub fn with_state<R>(f: impl FnOnce(&mut State) -> R) -> R {
    STATE.with(|s| f(&mut s.borrow_mut()))
}

// ---------------------------------------------------------------- helpers

pub fn is_weapon(id: &str) -> bool {
    id.ends_with("_sword")
        || id.ends_with("_axe")
        || id == "minecraft:mace"
        || id.ends_with("_spear")
        || id == "minecraft:trident"
}

/// Ray vs AABB (slab method). Mengembalikan jarak hit terdekat.
pub fn ray_hit(origin: [f64; 3], dir: [f64; 3], min: [f64; 3], max: [f64; 3]) -> Option<f64> {
    let mut t_near = 0.0f64;
    let mut t_far = f64::INFINITY;
    for axis in 0..3 {
        if dir[axis].abs() < 1e-9 {
            if origin[axis] < min[axis] || origin[axis] > max[axis] {
                return None;
            }
        } else {
            let mut t1 = (min[axis] - origin[axis]) / dir[axis];
            let mut t2 = (max[axis] - origin[axis]) / dir[axis];
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            t_near = t_near.max(t1);
            t_far = t_far.min(t2);
            if t_near > t_far {
                return None;
            }
        }
    }
    Some(t_near)
}

pub fn look_dir(yaw_deg: f32, pitch_deg: f32) -> [f64; 3] {
    let yaw = (yaw_deg as f64).to_radians();
    let pitch = (pitch_deg as f64).to_radians();
    [-yaw.sin() * pitch.cos(), -pitch.sin(), yaw.cos() * pitch.cos()]
}

pub fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn scale(a: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ray_hits_expanded_box() {
        let hit = ray_hit([0.0, 1.62, 0.0], [0.0, 0.0, 1.0], [-0.4, 0.0, 2.0], [0.4, 1.8, 2.6]);
        assert_eq!(hit, Some(2.0));
        assert!(ray_hit([0.0, 1.62, 0.0], [0.0, 0.0, -1.0], [-0.4, 0.0, 2.0], [0.4, 1.8, 2.6]).is_none());
    }

    #[test]
    fn settings_cycle() {
        let expand = setting("hitboxes_expand").unwrap();
        assert_eq!(next_value(expand, "95"), "100");
        assert_eq!(next_value(expand, "100"), "0");
        assert_eq!(button_label(expand, "10"), "Hitboxes expand: 0.10");
        let slot = setting("swap_target_slot").unwrap();
        assert_eq!(button_label(slot, "200"), "Swap ke slot: 2");
    }
}
