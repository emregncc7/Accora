<p align="center">
  <a href="README.md">English</a> &nbsp; · &nbsp; <a href="README.tr.md">Türkçe</a> &nbsp; · &nbsp; <a href="README.de.md">Deutsch</a> &nbsp; · &nbsp; <strong>Español</strong> &nbsp; · &nbsp; <a href="README.fr.md">Français</a>
</p>

![Accora](docs/accora.svg)

<h1 align="center">Accora</h1>
<p align="center"><strong>Elige la cuenta de IA adecuada para cada proyecto.</strong></p>

Accora reúne tus cuentas personales y de equipo en un PC con Windows. Elige un perfil por su nombre, fíjalo a un rol o permite que Accora seleccione una cuenta según las cuotas actuales. Prueba la vista previa con 12 perfiles ficticios sin iniciar sesión.

## Primeros pasos

1. Descarga `accora-0.2.0-windows-x64.zip` y `SHA256SUMS.txt` desde **Releases**. Compara el resultado del comando con una copia de confianza de las sumas de verificación.
2. Extrae el ZIP y abre `accora.exe`. Necesitas Windows x64 y Microsoft Edge WebView2. El ejecutable no tiene firma digital.
3. En **Ayarlar → Dil / Language**, elige **Español** y pulsa **Kaydet**. Algunos mensajes de la consola y de los proveedores mantienen su idioma original.
4. Pulsa **Añadir perfil** y dale un nombre único a la cuenta. **Guardar e iniciar sesión** abre la ventana del proveedor.
5. En **Proyectos → +**, abre una carpeta existente, crea una subcarpeta vacía o clona un repositorio Git por HTTPS.

```powershell
Get-FileHash .\accora-0.2.0-windows-x64.zip -Algorithm SHA256
```

## Cuentas y herramientas

| Proveedor | Herramienta local | Funciones |
| --- | --- | --- |
| Codex | `codex.exe` | Cuotas, revisión y edición con permiso explícito |
| Claude | `claude.exe` | Cuotas, revisión y gestor opcional |
| Gemini | `agy.exe` | Una sesión local compartida de Google, cuotas y revisión |
| DeepSeek | Windows `curl.exe` | API de pago, saldo y preguntas de texto directas |

En **Permisos del perfil** elige lectura, edición, creación y terminal por separado. Activa **Escribir archivos** también en el proyecto. Claude, Gemini y Codex escriben solo con **Aplicar a archivos**, `edit` o `manage --edit`. Usa `--file` para limitar las rutas de escritura.

Accora no instala herramientas. La selección automática requiere cuotas recientes de cinco horas y semanal. Una cuenta fijada a un rol se mantiene aunque se agote su cuota. El modo Fast puede aumentar el consumo.

El verde indica una medición de los últimos 15 minutos, el amarillo una antigua, el rojo una cuota agotada o un error y el gris la falta de datos. Antes de la tarea, Accora comprueba las cuotas desactualizadas de las cuentas implicadas.

Guarda un perfil de DeepSeek y conecta una clave de API para esta sesión en los detalles. El chat gratuito no cubre [los cargos de API](https://api-docs.deepseek.com/quick_start/pricing/). Confirma cada mensaje de pago. Solo se envía el texto actual, sin archivos ni historial. Pruebas sin conexión únicamente.

## Revisar código

> Revisa cómo procesa el analizador de fechas el 29 de febrero. Indica qué pruebas faltan sin modificar archivos.

Elige un perfil en el terminal del proyecto. Puedes asignar otro perfil de Claude como gestor para que seleccione fragmentos a partir de los nombres de archivos y símbolos. Ambos perfiles consumen tokens. Si ya conoces la función, delimita el alcance manualmente.

## Privacidad

- Mantén privada la carpeta `%LOCALAPPDATA%\Accora`. La base de datos contiene rutas de proyectos y datos de consumo. Las herramientas de los proveedores pueden guardar credenciales e historial.
- Accora no envía telemetría propia. El inicio de sesión, las consultas de cuotas, las tareas de IA y la clonación de repositorios pueden contactar con servicios externos. Incluso una revisión de solo lectura puede enviar código al proveedor.
- Los comandos locales están desactivados inicialmente. Si los habilitas, otros procesos de la misma cuenta de Windows podrán usarlos desde las carpetas autorizadas.

## Compilar desde el código fuente

Necesitas Rust estable para Windows x64 MSVC, Microsoft C++ Build Tools, Windows SDK y WebView2. El script trabaja sin conexión con la caché de Cargo. Consulta la [guía en inglés](README.md#build-from-source) para la descarga inicial.

```powershell
.\build.cmd test
.\build.cmd release
```

[Licencia MIT](LICENSE) · El paquete de Windows incluye avisos de las dependencias.
