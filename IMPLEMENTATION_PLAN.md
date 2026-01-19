# Implementation Plan: SpotiFLAC Flutter + Rust (Android nativo)

> Nota: intenté clonar `https://github.com/zarzet/SpotiFLAC-Mobile` en dos ocasiones (incluida esta entrega), pero la red devolvió `CONNECT tunnel failed, response 403`. Este plan incluye los pasos de análisis y mapeo, marcados como **pendientes** hasta que el repo sea accesible.

## 1) Análisis del repo original (pendiente por acceso)

### 1.1 Estructura objetivo
- **Ubicación**: `/go_backend/engine/` (matching por ISRC) y `/go_backend/providers/` (protocolos de descarga Tidal/Qobuz).

### 1.2 Acciones concretas
1. Identificar la función de matching por ISRC:
   - Localizar en `engine/` el flujo que recibe metadatos de Spotify y busca coincidencias por `ISRC` en los proveedores.
   - Mapear: entradas (Spotify track/album), normalización de ISRC, consultas a proveedores, scoring/selección final.
2. Identificar la obtención de streams cifrados:
   - Revisar en `providers/tidal` y `providers/qobuz` los endpoints usados y parámetros de autenticación.
   - Extraer el formato del manifest/stream (p. ej. FLAC encapsulado y cifrado), además del esquema de claves.
3. Documentar el flujo de desencapsulado FLAC:
   - Ubicar la rutina que descifra/transforma el stream en FLAC plano.

### 1.3 Evidencia a recolectar (cuando el repo sea accesible)
- Rutas exactas de archivos y funciones para ISRC y proveedores.
- Nombres de structs y modelos de respuesta.
- Algoritmos de cifrado y derivación de claves (p. ej. AES-CTR/CBC, HMAC, etc.).
- Ejemplos de parámetros críticos (headers, tokens, query params).

**Salida esperada**: diagrama de flujo y tabla de equivalencias entre Go y Rust (funciones/módulos/estructuras).

---

## 2) Crate Rust: `flac_core`

### 2.1 Estructura de carpetas propuesta
```
flac_core/
  Cargo.toml
  src/
    lib.rs
    engine/
      mod.rs
      isrc_match.rs
      scoring.rs
    providers/
      mod.rs
      tidal.rs
      qobuz.rs
      types.rs
    crypto/
      mod.rs
      key_derivation.rs
      aes.rs
    flac/
      mod.rs
      decrypt.rs
      demux.rs
    net/
      mod.rs
      client.rs
    errors.rs
```

### 2.2 Diseño de módulos
- `engine::isrc_match`: matching por ISRC con normalización y reglas de comparación.
- `engine::scoring`: selección final (preferencia por bitrate, formato, etc.).
- `providers::*`: clientes HTTP y parseo de respuestas (manifests, stream URLs, claves).
- `crypto::*`: derivación de claves y descifrado (p. ej. AES-CTR/CBC según proveedor).
- `flac::*`: desencapsulado y reconstrucción del FLAC final.
- `net::client`: wrapper de `reqwest` con timeout, retries y headers firmados.

### 2.3 Dependencias sugeridas
- `reqwest`, `serde`, `serde_json`, `bytes`, `thiserror`, `tokio`.
- `aes`, `ctr`, `cbc`, `block-modes` (según algoritmo detectado en el repo original).

---

## 3) Puente FFI con flutter_rust_bridge v2

### 3.1 Contrato de FFI (API Rust)
```rust
pub struct SegmentProgress {
    pub segment_index: u32,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
}

pub struct DownloadProgress {
    pub track_id: String,
    pub percent: f32,
    pub segments: Vec<SegmentProgress>,
}

pub async fn resolve_track_by_isrc(isrc: String) -> Result<ProviderTrack, FlacError>;

pub async fn download_track(
    provider_track: ProviderTrack,
    output_path: String,
    on_progress: impl Fn(DownloadProgress) + Send + 'static,
) -> Result<(), FlacError>;

pub async fn start_download(url: String, save_path: String) -> Result<String, FlacError>;
```

### 3.2 Estructura de archivos FRB
```
flutter_app/
  lib/
    bridge_generated.dart
    rust/
      api.dart
      frb_generated.dart
  rust/
    Cargo.toml (workspace con flac_core)
    src/
      api.rs (exponer funciones FRB)
```

### 3.3 Generación de bindings
- `flutter_rust_bridge_codegen` v2 con archivo `api.rs` como fuente.
- Generación de bindings a `lib/bridge_generated.dart`.

---

## 4) UI Flutter moderna (Material 3 + DynamicColor + Riverpod)

### 4.1 Arquitectura de estado
- `StateNotifier` o `AsyncNotifier` (Riverpod) por descarga.
- Estado por track con segmentos y progreso total.

### 4.2 Pantallas
1. **Pantalla principal**: input de ISRC/URL y botón de descarga.
2. **Lista de descargas**: cards con progreso total.
3. **Detalle**: progreso por segmentos (listado de chunks).

### 4.3 UI/UX
- `MaterialApp` con `useMaterial3: true`.
- `DynamicColorBuilder` para esquemas dinámicos (Android 12+).
- Indicador de progreso por segmento (ej. `LinearProgressIndicator`).

---

## 5) Configuración de build Android (SDK/NDK por script)

### 5.1 Variables de entorno
```bash
export ANDROID_SDK_ROOT="$HOME/Android/Sdk"
export ANDROID_NDK_HOME="$ANDROID_SDK_ROOT/ndk/26.1.10909125"
export PATH="$ANDROID_SDK_ROOT/cmdline-tools/latest/bin:$ANDROID_SDK_ROOT/platform-tools:$PATH"
```

### 5.2 Instalación SDK/NDK (cmdline)
```bash
sdkmanager --install \
  "platform-tools" \
  "platforms;android-34" \
  "build-tools;34.0.0" \
  "ndk;26.1.10909125"
```

### 5.3 Compilación Rust para Android
```bash
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android

cargo install cargo-ndk

cargo ndk -t arm64-v8a -t x86_64 -o ./flutter_app/android/app/src/main/jniLibs \
  build --release -p flac_core
```

### 5.4 Flutter build
```bash
flutter build apk --release
```

### 5.5 Variables de entorno Android (requeridas por CLI)
```bash
export ANDROID_HOME="$HOME/Android/Sdk"
export NDK_HOME="$ANDROID_HOME/ndk/26.1.10909125"
```

---

## 6) Entregable final
- Documento de mapeo Go→Rust (funciones y módulos).
- Crate `flac_core` con lógica de providers y descifrado.
- Puente FRB v2 listo (bindings Dart generados).
- UI Flutter con Material 3 + DynamicColor + Riverpod.
- Scripts de build reproducibles sin Android Studio.
- Estrategia de pruebas automatizadas (mocking, integridad de audio, benchmarking).

---

## 7) Arquitectura local-first (capas)
- **Capa de Presentación (Flutter)**: UI, animaciones, manejo de estado ligero.
- **Capa de Enlace (Bridge/FFI)**: comunicación Dart ↔ Rust con FRB v2.
- **Capa de Potencia (Rust)**: descarga multihilo, descifrado de chunks y reconstrucción FLAC.

---

## 8) Estrategia de pruebas automatizadas (propuesta)
1. **Integridad de audio**: script con `ffprobe`/`mediainfo` para validar formato FLAC y bitrate tras descarga.
2. **Benchmarking CPU**: medición de uso de CPU durante descifrado multihilo (5 descargas simultáneas).
3. **Mocking de APIs**: servidor local que simule respuestas de Tidal/Qobuz para tests sin consumo de datos reales.

---

## 9) Siguientes pasos (pendientes)
1. Habilitar acceso al repo original para completar el análisis.
2. Confirmar los algoritmos de cifrado exactos (Tidal/Qobuz).
3. Ajustar `flac_core` con el protocolo real de manifests/keys.
