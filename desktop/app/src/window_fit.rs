// Coordenadas físicas: janela externa e área útil do monitor escolhido.
pub(super) fn fit(
    (x, y, w, h): (i32, i32, i32, i32),
    (ax, ay, aw, ah): (i32, i32, i32, i32),
    grow: bool,
) -> (i32, i32, i32, i32) {
    let (w, h) = if grow {
        (aw, ah)
    } else {
        (w.min(aw), h.min(ah))
    };
    (x.clamp(ax, ax + aw - w), y.clamp(ay, ay + ah - h), w, h)
}

/// Igual a `fit`, mas mede o retângulo visível (DWM), não o externo: a janela sem decoração tem
/// borda invisível de redimensionamento (~9 px) que estoura a área útil sem estourar de fato.
/// Devolve o retângulo externo a aplicar.
pub(super) fn fit_visible(
    outer: (i32, i32, i32, i32),
    (vx, vy, vw, vh): (i32, i32, i32, i32),
    area: (i32, i32, i32, i32),
    grow: bool,
) -> (i32, i32, i32, i32) {
    let (l, t) = (vx - outer.0, vy - outer.1);
    let (dw, dh) = (outer.2 - vw, outer.3 - vh);
    let (x, y, w, h) = fit((vx, vy, vw, vh), area, grow);
    (x - l, y - t, w + dw, h + dh)
}

pub(super) fn retry_current(scheduled: u64, latest: u64) -> bool {
    scheduled == latest
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn restored_and_both_halves_stay_put() {
        let area = (-1920, 40, 1920, 1040);
        for rect in [
            (-1680, 200, 800, 500),
            (-1680, 200, 1200, 850),
            (-1920, 40, 960, 1040),
            (-960, 40, 960, 1040),
        ] {
            assert_eq!(fit(rect, area, false), rect);
        }
    }
    #[test]
    fn recover_after_monitor_or_scale_change() {
        assert_eq!(
            fit((2500, 400, 2000, 1200), (0, 0, 1600, 900), false),
            (0, 0, 1600, 900)
        );
        assert_eq!(
            fit((-2000, 100, 800, 500), (0, 0, 1600, 900), false),
            (0, 100, 800, 500)
        );
    }
    // Medidas reais (2026-12-18, área útil 0,0,1920,1008, borda invisível 9 px em L/R/B).
    #[test]
    fn bottom_resize_near_taskbar_keeps_top_051() {
        let area = (0, 0, 1920, 1008);
        let outer = (450, 372, 1350, 640);
        assert_eq!(fit_visible(outer, (459, 372, 1332, 631), area, false), outer);
        assert_ne!(fit(outer, area, false), outer); // o defeito: externo estoura, puxava y para 0
    }
    #[test]
    fn snap_halves_are_preserved_052() {
        let area = (0, 0, 1920, 1008);
        for (outer, vis) in [
            ((951, 0, 978, 1017), (960, 0, 960, 1008)),
            ((-9, 0, 978, 1017), (0, 0, 960, 1008)),
        ] {
            assert_eq!(fit_visible(outer, vis, area, false), outer);
        }
    }
    #[test]
    fn real_overflow_still_pulled_in() {
        assert_eq!(
            fit_visible((1500, 100, 918, 509), (1509, 100, 900, 500), (0, 0, 1920, 1008), false),
            (1011, 100, 918, 509)
        );
    }
    #[test]
    fn release_after_newer_move_or_dpi_event_discards_old_retry() {
        assert!(retry_current(2, 2));
        assert!(!retry_current(1, 2));
    }
}
