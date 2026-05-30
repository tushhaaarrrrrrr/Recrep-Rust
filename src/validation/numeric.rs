pub fn validate_i64(value: i64, field: &str, min: i64, max: i64) -> Result<i64, String> {
    if value < min || value > max {
        Err(format!("{field} must be between {min} and {max}"))
    } else {
        Ok(value)
    }
}

pub fn validate_f64(value: f64, field: &str, min: f64, max: f64) -> Result<f64, String> {
    if !value.is_finite() || value.is_nan() || value.is_sign_negative() && value == 0.0 {
        return Err(format!("{field} must be a finite positive number"));
    }
    if value < min || value > max {
        Err(format!("{field} must be between {min} and {max}"))
    } else {
        Ok(value)
    }
}
