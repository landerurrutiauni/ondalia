//! Contraseñas y enlaces de las listas: en el disco van cifrados.
//!
//! Los cifra Windows (DPAPI, `CryptProtectData`) con una clave ligada a la
//! cuenta de usuario: ni otro usuario ni otro ordenador pueden leerlos. No
//! protege de un programa que ya se ejecute con esa misma cuenta.
//!
//! El cifrado va en la propia serialización de [`Secret`], así que nada que
//! use este tipo puede acabar en un archivo sin cifrar por descuido.

use std::fmt;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde::{Deserialize, Deserializer, Serialize, Serializer, ser};

/// Delante de lo cifrado, para distinguirlo de lo que guardaron sin cifrar
/// las versiones anteriores a esta. Sigue siendo un texto: si se vuelve a una
/// versión antigua, falla la contraseña pero no se pierden las listas.
const PREFIX: &str = "dpapi:";

#[derive(Clone)]
pub struct Secret {
    /// `None` si está cifrado y Windows no deja leerlo (viene de otro
    /// ordenador o de otro usuario).
    text: Option<String>,
    /// Tal como está en el disco, si ya está cifrado.
    stored: Option<String>,
}

impl Secret {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: Some(text.into()),
            stored: None,
        }
    }

    fn from_disk(value: String) -> Self {
        match value.strip_prefix(PREFIX).map(|b| STANDARD.decode(b)) {
            Some(Ok(blob)) => Self {
                text: dpapi::unprotect(&blob).and_then(|b| String::from_utf8(b).ok()),
                // Aunque no se pueda leer se conserva: quizá se vuelva a
                // abrir donde se cifró.
                stored: Some(value),
            },
            _ => Self::new(value),
        }
    }

    /// El texto, o `None` si Windows no deja descifrarlo.
    pub fn expose(&self) -> Option<&str> {
        self.text.as_deref()
    }

    /// ¿Está ya cifrado en el disco?
    pub fn is_encrypted(&self) -> bool {
        self.stored.is_some()
    }
}

/// No enseña el contenido, para que no acabe en `errores.log`.
impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(***)")
    }
}

impl Serialize for Secret {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        if let Some(stored) = &self.stored {
            return s.serialize_str(stored);
        }
        // Si Windows no puede cifrar, se falla: el archivo anterior se queda
        // como estaba y no se escribe nada en claro.
        let text = self.text.as_deref().unwrap_or_default();
        match encrypt(text) {
            Some(stored) => s.serialize_str(&stored),
            None => Err(ser::Error::custom("no se pudo cifrar")),
        }
    }
}

impl<'de> Deserialize<'de> for Secret {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        String::deserialize(d).map(Self::from_disk)
    }
}

/// Cifra y comprueba que se puede volver a leer: lo que se guarda sustituye a
/// la única copia de la contraseña.
fn encrypt(text: &str) -> Option<String> {
    let blob = dpapi::protect(text.as_bytes())?;
    (dpapi::unprotect(&blob)? == text.as_bytes())
        .then(|| format!("{PREFIX}{}", STANDARD.encode(blob)))
}

#[cfg(windows)]
mod dpapi {
    use std::ptr::{null, null_mut};

    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
    };

    pub fn protect(data: &[u8]) -> Option<Vec<u8>> {
        call(data, |input, output| unsafe {
            CryptProtectData(
                input,
                null(),
                null(),
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                output,
            )
        })
    }

    pub fn unprotect(data: &[u8]) -> Option<Vec<u8>> {
        call(data, |input, output| unsafe {
            CryptUnprotectData(
                input,
                null_mut(),
                null(),
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                output,
            )
        })
    }

    /// Las dos funciones reciben un bloque y devuelven otro que reserva
    /// Windows y hay que liberar.
    fn call(
        data: &[u8],
        f: impl FnOnce(*const CRYPT_INTEGER_BLOB, *mut CRYPT_INTEGER_BLOB) -> i32,
    ) -> Option<Vec<u8>> {
        let input = CRYPT_INTEGER_BLOB {
            cbData: u32::try_from(data.len()).ok()?,
            // Windows no escribe en la entrada, aunque el tipo lo permita.
            pbData: data.as_ptr().cast_mut(),
        };
        let mut output = CRYPT_INTEGER_BLOB {
            cbData: 0,
            pbData: null_mut(),
        };
        if f(&input, &mut output) == 0 || output.pbData.is_null() {
            return None;
        }
        // SAFETY: la llamada ha ido bien, así que `output` apunta a `cbData`
        // bytes reservados por Windows, que se copian antes de liberarlos.
        unsafe {
            let bytes = std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
            LocalFree(output.pbData.cast());
            Some(bytes)
        }
    }
}

/// Ondalia solo se publica para Windows. En otro sistema haría falta su propio
/// almacén de claves; mientras no lo haya, no se guarda ningún secreto.
#[cfg(not(windows))]
mod dpapi {
    pub fn protect(_: &[u8]) -> Option<Vec<u8>> {
        None
    }

    pub fn unprotect(_: &[u8]) -> Option<Vec<u8>> {
        None
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    fn read(json: &str) -> Secret {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn is_encrypted_on_disk_and_reads_back() {
        for text in [
            "p@ss ñ€ \"1\"",
            "",
            "http://h:8080/get.php?username=u&password=p",
        ] {
            let json = serde_json::to_string(&Secret::new(text)).unwrap();
            assert!(json.starts_with("\"dpapi:"), "{json}");
            assert!(text.is_empty() || !json.contains(text));
            let back = read(&json);
            assert_eq!(back.expose(), Some(text));
            assert!(back.is_encrypted());
            // Guardar otra vez sin cambios deja lo mismo.
            assert_eq!(serde_json::to_string(&back).unwrap(), json);
        }
    }

    #[test]
    fn reads_what_older_versions_left_in_plain_text() {
        let s = read(r#""secreto""#);
        assert_eq!(s.expose(), Some("secreto"));
        assert!(!s.is_encrypted());
        assert!(!serde_json::to_string(&s).unwrap().contains("secreto"));
    }

    #[test]
    fn keeps_what_this_computer_cannot_decrypt() {
        // Un bloque que Windows no reconoce, como el de otro ordenador.
        let json = r#""dpapi:AQAAANCMnd8BFdERjHoAwE/Cl+sBAAAA""#;
        let s = read(json);
        assert_eq!(s.expose(), None);
        assert_eq!(serde_json::to_string(&s).unwrap(), json);
    }

    #[test]
    fn debug_output_hides_the_text() {
        assert!(!format!("{:?}", Secret::new("secreto")).contains("secreto"));
    }
}
