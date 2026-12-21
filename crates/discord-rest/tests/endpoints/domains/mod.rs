//! 分野ごとの登録。分野は `pending/<分野>.txt` と同じ。

mod core;

use crate::registry::Registry;

pub fn register(r: &mut Registry) {
    core::register(r);
}
