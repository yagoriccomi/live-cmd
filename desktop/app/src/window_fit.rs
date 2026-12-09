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
    #[test]
    fn release_after_newer_move_or_dpi_event_discards_old_retry() {
        assert!(retry_current(2, 2));
        assert!(!retry_current(1, 2));
    }
}
