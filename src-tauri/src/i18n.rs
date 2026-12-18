//! Idioma de los mensajes que genera el backend (errores de red, avisos del
//! reproductor...). La interfaz traduce el resto de textos por su cuenta y le
//! dice aquí qué idioma ha elegido el usuario.

use std::sync::atomic::{AtomicBool, Ordering};

static ENGLISH: AtomicBool = AtomicBool::new(false);

pub fn set_english(english: bool) {
    ENGLISH.store(english, Ordering::Relaxed);
}

pub fn english() -> bool {
    #[cfg(test)]
    if let Some(v) = TEST_LANG.with(std::cell::Cell::get) {
        return v;
    }
    ENGLISH.load(Ordering::Relaxed)
}

// En las pruebas, el idioma se cambia solo para el hilo de cada prueba: las
// pruebas corren en paralelo y otras comprueban los textos en español.
#[cfg(test)]
thread_local! {
    static TEST_LANG: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

/// Texto en el idioma elegido, con las variables del ámbito como en
/// `format!`: `tr!("No se pudo abrir {name}.", "Couldn't open {name}.")`.
#[macro_export]
macro_rules! tr {
    ($es:literal, $en:literal $(,)?) => {
        if $crate::i18n::english() {
            format!($en)
        } else {
            format!($es)
        }
    };
}

#[cfg(test)]
mod tests {
    #[test]
    fn picks_the_language() {
        let host = "example.com";
        super::TEST_LANG.with(|l| l.set(Some(true)));
        assert_eq!(
            tr!("{host} no responde.", "{host} isn't responding."),
            "example.com isn't responding."
        );
        super::TEST_LANG.with(|l| l.set(Some(false)));
        assert_eq!(
            tr!("{host} no responde.", "{host} isn't responding."),
            "example.com no responde."
        );
    }
}
