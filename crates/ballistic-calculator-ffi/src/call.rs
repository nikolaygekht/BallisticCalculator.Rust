//! The calling convention shared by every C function: argument reading, JSON, panics, the
//! output string.

use std::any::Any;
use std::ffi::{CStr, CString, c_char};
use std::panic::{self, AssertUnwindSafe};
use std::ptr;

use ballistic_calculator_wasm::error::{FacadeError, INTERNAL, from_serde};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::BcStatus;

/// The result of the body of a C function: the output text (`None`: no output text), or the
/// error.
pub type Outcome = Result<Option<String>, FacadeError>;

/// Runs the body of a C function: clears `*output`, catches a panic (→
/// [`BcStatus::Internal`]), and stores the output text or the error message in `*output`.
///
/// # Safety
///
/// `output` is null or valid for writing one pointer.
pub unsafe fn run(output: *mut *mut c_char, body: impl FnOnce() -> Outcome) -> BcStatus {
    if output.is_null() {
        return BcStatus::InvalidInput;
    }
    // SAFETY: the caller guarantees `output` is valid for writes
    unsafe { output.write(ptr::null_mut()) };
    let (status, text) = match panic::catch_unwind(AssertUnwindSafe(body)) {
        Ok(Ok(text)) => (BcStatus::Ok, text),
        Ok(Err(error)) => (BcStatus::from_code(error.code), Some(error.message)),
        Err(payload) => (
            BcStatus::Internal,
            Some(format!("panic: {}", panic_message(payload.as_ref()))),
        ),
    };
    let Some(text) = text else {
        return status;
    };
    let (status, text) = match CString::new(text) {
        Ok(text) => (status, text),
        // an output text (XML, SVG, a measurement) with a NUL cannot cross as a C string
        Err(_) if status == BcStatus::Ok => (
            BcStatus::Internal,
            c"the result contains a NUL character".to_owned(),
        ),
        // a message quoting the input: show the NUL
        Err(e) => {
            let mut bytes = e.into_vec();
            bytes.retain(|b| *b != 0);
            (status, CString::new(bytes).unwrap_or_default())
        }
    };
    // SAFETY: as above
    unsafe { output.write(text.into_raw()) };
    status
}

/// The text of a panic payload.
fn panic_message(payload: &(dyn Any + Send)) -> &str {
    if let Some(s) = payload.downcast_ref::<&str>() {
        s
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s
    } else {
        "unknown"
    }
}

/// A text argument: a NUL-terminated UTF-8 string. Null or not UTF-8: `INVALID_INPUT` naming
/// the argument.
///
/// # Safety
///
/// `text` is null or points to a NUL-terminated string that stays valid and unchanged for
/// `'a`.
pub unsafe fn text<'a>(text: *const c_char, name: &str) -> Result<&'a str, FacadeError> {
    if text.is_null() {
        return Err(FacadeError::invalid_input(format!(
            "{name}: a null pointer"
        )));
    }
    // SAFETY: the caller guarantees a valid NUL-terminated string
    unsafe { CStr::from_ptr(text) }
        .to_str()
        .map_err(|e| FacadeError::invalid_input(format!("{name}: not UTF-8 text: {e}")))
}

/// Parses a JSON argument (`INVALID_INPUT` when it is not the expected object).
pub fn from_json<T: DeserializeOwned>(text: &str, name: &str) -> Result<T, FacadeError> {
    serde_json::from_str(text).map_err(|e| from_serde(format!("{name}: {e}")))
}

/// Serializes a result as JSON (`INTERNAL` when it cannot be: a bug).
pub fn to_json<T: Serialize>(value: &T) -> Outcome {
    serde_json::to_string(value)
        .map(Some)
        .map_err(|e| FacadeError::new(INTERNAL, e.to_string()))
}

/// A function of one JSON argument returning JSON.
///
/// # Safety
///
/// As [`run`] and [`text`].
pub unsafe fn json_to_json<I: DeserializeOwned, O: Serialize>(
    input: *const c_char,
    output: *mut *mut c_char,
    f: impl FnOnce(&I) -> Result<O, FacadeError>,
) -> BcStatus {
    // SAFETY: forwarded from the caller
    unsafe {
        run(output, || {
            let input = from_json(text(input, "input")?, "input")?;
            to_json(&f(&input)?)
        })
    }
}

/// A function of one JSON argument returning text (a file).
///
/// # Safety
///
/// As [`run`] and [`text`].
pub unsafe fn json_to_text<I: DeserializeOwned>(
    input: *const c_char,
    output: *mut *mut c_char,
    f: impl FnOnce(&I) -> Result<String, FacadeError>,
) -> BcStatus {
    // SAFETY: forwarded from the caller
    unsafe {
        run(output, || {
            let input = from_json(text(input, "input")?, "input")?;
            Ok(Some(f(&input)?))
        })
    }
}

/// A function of one text argument (a file) returning JSON.
///
/// # Safety
///
/// As [`run`] and [`text`].
pub unsafe fn text_to_json<O: Serialize>(
    input: *const c_char,
    output: *mut *mut c_char,
    f: impl FnOnce(&str) -> Result<O, FacadeError>,
) -> BcStatus {
    // SAFETY: forwarded from the caller
    unsafe { run(output, || to_json(&f(text(input, "text")?)?)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn outcome(body: impl FnOnce() -> Outcome) -> (BcStatus, Option<String>) {
        let mut output = ptr::null_mut();
        let status = unsafe { run(&mut output, body) };
        let text = (!output.is_null()).then(|| {
            let text = unsafe { CStr::from_ptr(output) }
                .to_str()
                .unwrap()
                .to_owned();
            unsafe { crate::bc_free_string(output) };
            text
        });
        (status, text)
    }

    #[test]
    fn a_panic_is_internal() {
        let (status, text) = outcome(|| panic!("boom"));
        assert_eq!(status, BcStatus::Internal);
        assert_eq!(text.unwrap(), "panic: boom");
        let (status, text) = outcome(|| panic!("{}", String::from("formatted")));
        assert_eq!(status, BcStatus::Internal);
        assert_eq!(text.unwrap(), "panic: formatted");
    }

    #[test]
    fn a_result_with_a_nul_is_internal() {
        let (status, text) = outcome(|| Ok(Some("a\0b".into())));
        assert_eq!(status, BcStatus::Internal);
        assert_eq!(text.unwrap(), "the result contains a NUL character");
    }

    #[test]
    fn a_message_with_a_nul_drops_it() {
        let (status, text) = outcome(|| Err(FacadeError::new("INVALID_MEASUREMENT", "x: `a\0b`")));
        assert_eq!(status, BcStatus::InvalidMeasurement);
        assert_eq!(text.unwrap(), "x: `ab`");
    }

    #[test]
    fn no_output_text() {
        assert_eq!(outcome(|| Ok(None)), (BcStatus::Ok, None));
    }

    #[test]
    fn an_unknown_code_is_error() {
        let (status, text) = outcome(|| Err(FacadeError::new("SOMETHING_NEW", "m")));
        assert_eq!(status, BcStatus::Error);
        assert_eq!(text.unwrap(), "m");
    }
}
