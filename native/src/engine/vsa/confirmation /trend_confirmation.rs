use crate::types::Candle;
use crate::engine::vsa::models::ConfirmationAnalysis;

/// Confirmation de tendance par le volume
pub fn confirm(candles: &[Candle]) -> ConfirmationAnalysis {
    if candles.len() < 20 {
        return ConfirmationAnalysis {
            trend_confirmed: false,
            reversal_detected: false,
            reversal_direction: String::new(),
            strength: 0.0,
        };
    }

    let last_20 = &candles[candles.len() - 20..];
    let first_half = &last_20[..10];
    let second_half = &last_20[10..];

    let price_change = second_half[9].close - first_half[0].close;

    let avg_vol_first: f64 = first_half.iter().map(|c| c.volume).sum::<f64>() / 10.0;
    let avg_vol_second: f64 = second_half.iter().map(|c| c.volume).sum::<f64>() / 10.0;

    let volume_trend = avg_vol_second - avg_vol_first;
    let volume_ratio = if avg_vol_first > 0.0 {
        avg_vol_second / avg_vol_first
    } else {
        1.0
    };

    // Tendance haussière confirmée : prix en hausse + volume en hausse
    // Tendance baissière confirmée : prix en baisse + volume en hausse
    let trend_confirmed = if price_change > 0.0 && volume_trend > 0.0 {
        true
    } else if price_change < 0.0 && volume_trend > 0.0 {
        true
    } else {
        false
    };

    let strength = if trend_confirmed {
        let price_strength = (price_change.abs() * 100.0).min(1.0);
        let vol_strength = volume_ratio.min(1.0);
        let combined = price_strength * 0.5 + vol_strength * 0.5;
        if combined > 1.0 {
            1.0
        } else if combined < 0.3 {
            0.3
        } else {
            combined
        }
    } else {
        0.2
    };

    ConfirmationAnalysis {
        trend_confirmed,
        reversal_detected: false,
        reversal_direction: String::new(),
        strength,
    }
}