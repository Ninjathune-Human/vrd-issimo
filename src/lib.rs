//! Moteur de VRD-ISSIMO.
//! Unités : m, radians, pentes en m/m. Repère local (x est, y nord). Déport d > 0 à droite de l'axe.
//! Courbure k > 0 : virage à gauche.

pub mod axe;
pub mod export;
pub mod long;
pub mod projet;
pub mod relief;
pub mod travers;

use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::cell::RefCell;

// ---------------------------------------------------------------- interface WebAssembly : JSON en entrée, JSON en sortie

thread_local! {
    static SORTIE: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static RELIEF: RefCell<relief::Relief> = RefCell::new(relief::Relief::default());
    static ETUDE: RefCell<Option<projet::Etude>> = const { RefCell::new(None) };
}

#[no_mangle]
pub extern "C" fn alloc(n: usize) -> *mut u8 {
    let mut v: Vec<u8> = Vec::with_capacity(n.max(1));
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

/// # Safety
/// `p` doit provenir de `alloc(n)`.
#[no_mangle]
pub unsafe extern "C" fn dealloc(p: *mut u8, n: usize) { drop(Vec::from_raw_parts(p, 0, n.max(1))); }

#[no_mangle]
pub extern "C" fn out_len() -> usize { SORTIE.with(|o| o.borrow().len()) }

/// # Safety
/// `p` doit pointer vers `n` octets lisibles.
unsafe fn appel<I: DeserializeOwned, O: Serialize>(p: *const u8, n: usize, f: impl FnOnce(I) -> O) -> *const u8 {
    let octets = match serde_json::from_slice::<I>(std::slice::from_raw_parts(p, n)) {
        Ok(v) => serde_json::to_vec(&f(v)).unwrap_or_default(),
        Err(e) => serde_json::to_vec(&serde_json::json!({ "error": e.to_string() })).unwrap_or_default(),
    };
    SORTIE.with(|o| { *o.borrow_mut() = octets; o.borrow().as_ptr() })
}

/// Relief : `n` octets, altitudes en flottants de 32 bits petit-boutistes, du sud au nord. Rend ses courbes de niveau.
///
/// # Safety
/// `p` doit pointer vers `n` octets lisibles.
#[no_mangle]
pub unsafe extern "C" fn charger_relief(p: *const u8, n: usize, nx: usize, x: f64, y: f64, px: f64, py: f64) -> *const u8 {
    let z = std::slice::from_raw_parts(p, n).chunks_exact(4).map(|b| {
        let v = f32::from_le_bytes([b[0], b[1], b[2], b[3]]);
        if v > -500.0 { v } else { f32::NAN }
    }).collect();
    let r = relief::Relief { o: [x, y], pas: [px, py], nx, z };
    let octets = serde_json::to_vec(&relief::courbes(&r)).unwrap_or_default();
    RELIEF.with(|q| *q.borrow_mut() = r);
    SORTIE.with(|o| { *o.borrow_mut() = octets; o.borrow().as_ptr() })
}

/// # Safety
/// `p` doit pointer vers `n` octets lisibles.
#[no_mangle]
pub unsafe extern "C" fn projet_json(p: *const u8, n: usize) -> *const u8 {
    appel(p, n, |d: projet::Demande| {
        let (plan, etude) = RELIEF.with(|r| projet::etudier(&d, &r.borrow())).map_or((None, None), |(p, e)| (Some(p), e));
        ETUDE.with(|e| *e.borrow_mut() = etude);
        plan
    })
}

#[derive(Deserialize)]
struct EnTravers { s: f64 }

/// # Safety
/// `p` doit pointer vers `n` octets lisibles.
#[no_mangle]
pub unsafe extern "C" fn travers_json(p: *const u8, n: usize) -> *const u8 {
    appel(p, n, |d: EnTravers| ETUDE.with(|e| e.borrow().as_ref().map(|e| e.travers(d.s))))
}

/// Fichiers d'export du dernier projet calculé : nom et contenu de chacun.
///
/// # Safety
/// `p` doit pointer vers `n` octets lisibles.
#[no_mangle]
pub unsafe extern "C" fn exporter_json(p: *const u8, n: usize) -> *const u8 {
    appel(p, n, |d: export::Export| ETUDE.with(|e| RELIEF.with(|r| e.borrow().as_ref().map(|e| export::exporter(&d, e, &r.borrow())))))
}
