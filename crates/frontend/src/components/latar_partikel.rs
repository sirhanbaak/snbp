use crate::state::AppContext;
use leptos::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

struct Partikel {
    x: f64,
    y: f64,
    r: f64,
    sudut: f64,
    laju: f64,
    putar: f64,
    alpha: f64,
    fase: f64,
    kilap: f64,
    warna: usize,
}

fn partikel_baru(w: f64, h: f64) -> Partikel {
    let acak = web_sys::js_sys::Math::random;
    Partikel {
        x: acak() * w,
        y: acak() * h,
        r: 0.7 + acak() * 2.1,
        sudut: acak() * std::f64::consts::TAU,
        laju: 0.35 + acak() * 1.45,
        putar: (acak() - 0.5) * 0.03,
        alpha: 0.12 + acak() * 0.30,
        fase: acak() * std::f64::consts::TAU,
        kilap: 0.5 + acak() * 1.6,
        warna: (acak() * 3.0) as usize % 3,
    }
}

/// Latar partikel ringan khusus layar login: titik-titik kecil melayang dengan
/// arah melengkung acak + kejutan belok sesekali, kecepatan bervariasi, dan
/// jejak ekor pendek mengikuti laju sesaat (canvas `position: fixed`,
/// `z-index: 0`). Loop memakai interval 33ms (~30fps), berhenti menggambar saat
/// tab tersembunyi, dan hanya menggambar satu frame statis bila pengguna memilih
/// `prefers-reduced-motion`.
#[component]
pub fn LatarPartikel() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let canvas_ref: NodeRef<leptos::html::Canvas> = NodeRef::new();
    let palet: Rc<RefCell<Vec<(u8, u8, u8)>>> = Rc::new(RefCell::new(vec![
        (101, 163, 13),
        (15, 118, 110),
        (109, 40, 217),
    ]));

    {
        let palet = palet.clone();
        Effect::new(move |_| {
            *palet.borrow_mut() = if ctx.tema_gelap.get() {
                vec![(200, 241, 105), (94, 234, 212), (167, 139, 250)]
            } else {
                vec![(101, 163, 13), (15, 118, 110), (109, 40, 217)]
            };
        });
    }

    Effect::new(move |_| {
        let Some(canvas) = canvas_ref.get() else {
            return;
        };
        let Some(win) = web_sys::window() else {
            return;
        };
        let Some(doc) = win.document() else {
            return;
        };
        let Ok(Some(obj)) = canvas.get_context("2d") else {
            return;
        };
        let Ok(gambar) = obj.dyn_into::<web_sys::CanvasRenderingContext2d>() else {
            return;
        };

        let dpr = win.device_pixel_ratio().min(2.0);
        let ukuran = Rc::new(RefCell::new((0.0_f64, 0.0_f64)));
        let daftar: Rc<RefCell<Vec<Partikel>>> = Rc::new(RefCell::new(Vec::new()));

        let atur_ulang = {
            let win = win.clone();
            let canvas = canvas.clone();
            let gambar = gambar.clone();
            let ukuran = ukuran.clone();
            let daftar = daftar.clone();
            Rc::new(move || {
                let w = win
                    .inner_width()
                    .ok()
                    .and_then(|v| v.as_f64())
                    .unwrap_or(1280.0);
                let h = win
                    .inner_height()
                    .ok()
                    .and_then(|v| v.as_f64())
                    .unwrap_or(800.0);
                canvas.set_width((w * dpr).max(1.0) as u32);
                canvas.set_height((h * dpr).max(1.0) as u32);
                let _ = gambar.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);
                gambar.set_line_cap("round");
                *ukuran.borrow_mut() = (w, h);
                let target = ((w * h) / 16000.0).clamp(48.0, 120.0) as usize;
                let mut list = daftar.borrow_mut();
                while list.len() < target {
                    list.push(partikel_baru(w, h));
                }
                list.truncate(target);
            })
        };
        atur_ulang();
        let langkah = {
            let doc = doc.clone();
            let gambar = gambar.clone();
            let ukuran = ukuran.clone();
            let daftar = daftar.clone();
            let palet = palet.clone();
            Rc::new(move || {
                if doc.hidden() {
                    return;
                }
                let (w, h) = *ukuran.borrow();
                if w <= 0.0 || h <= 0.0 {
                    return;
                }
                gambar.clear_rect(0.0, 0.0, w, h);
                let acak = web_sys::js_sys::Math::random;
                let t = web_sys::js_sys::Date::now() / 1000.0;
                let palet = palet.borrow();
                for p in daftar.borrow_mut().iter_mut() {
                    // Arah melengkung + kejutan belok acak agar gerakan organik.
                    p.sudut += p.putar + (acak() - 0.5) * 0.06;
                    if acak() < 0.015 {
                        p.putar = (acak() - 0.5) * 0.05;
                    }
                    let vx = p.sudut.cos() * p.laju;
                    let vy = p.sudut.sin() * p.laju;
                    p.x += vx;
                    p.y += vy;
                    if p.x < -8.0 {
                        p.x = w + 8.0;
                    } else if p.x > w + 8.0 {
                        p.x = -8.0;
                    }
                    if p.y < -8.0 {
                        p.y = h + 8.0;
                    } else if p.y > h + 8.0 {
                        p.y = -8.0;
                    }
                    let kelip = 0.55 + 0.45 * (t * p.kilap + p.fase).sin();
                    let (r, g, b) = palet[p.warna % palet.len()];
                    let alfa = (p.alpha * kelip).clamp(0.0, 1.0);
                    // Jejak ekor pendek mengikuti kecepatan sesaat.
                    gambar.set_stroke_style_str(&format!(
                        "rgba({r},{g},{b},{:.3})",
                        alfa * 0.45
                    ));
                    gambar.set_line_width((p.r * 0.85).max(0.6));
                    gambar.begin_path();
                    gambar.move_to(p.x - vx * 6.5, p.y - vy * 6.5);
                    gambar.line_to(p.x, p.y);
                    gambar.stroke();
                    gambar.set_fill_style_str(&format!("rgba({r},{g},{b},{:.3})", alfa));
                    gambar.begin_path();
                    let _ = gambar.arc(p.x, p.y, p.r, 0.0, std::f64::consts::TAU);
                    gambar.fill();
                }
            })
        };

        let kurangi_gerak = win
            .match_media("(prefers-reduced-motion: reduce)")
            .ok()
            .flatten()
            .map(|m| m.matches())
            .unwrap_or(false);

        let resize_handle = {
            let atur = atur_ulang.clone();
            let langkah = langkah.clone();
            window_event_listener(leptos::ev::resize, move |_| {
                atur();
                if kurangi_gerak {
                    langkah();
                }
            })
        };

        if kurangi_gerak {
            langkah();
            on_cleanup(move || drop(resize_handle));
        } else {
            let cb = StoredValue::new_local(None::<Closure<dyn FnMut()>>);
            let id_interval = StoredValue::new_local(0_i32);
            let langkah2 = langkah.clone();
            cb.set_value(Some(Closure::new(move || langkah2())));
            let id = cb
                .with_value(|c| {
                    win.set_interval_with_callback_and_timeout_and_arguments_0(
                        c.as_ref().unwrap().as_ref().unchecked_ref(),
                        33,
                    )
                })
                .unwrap_or(0);
            id_interval.set_value(id);
            on_cleanup(move || {
                if let Some(w) = web_sys::window() {
                    w.clear_interval_with_handle(id_interval.get_value());
                }
                cb.set_value(None);
                drop(resize_handle);
            });
        }
    });

    view! {
        <canvas node_ref=canvas_ref class="login-particles" aria-hidden="true"></canvas>
    }
}