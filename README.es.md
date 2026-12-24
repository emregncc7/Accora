<p align="center">
  <a href="README.md">English</a> &nbsp; · &nbsp; <a href="README.tr.md">Türkçe</a> &nbsp; · &nbsp; <a href="README.de.md">Deutsch</a> &nbsp; · &nbsp; <strong>Español</strong> &nbsp; · &nbsp; <a href="README.fr.md">Français</a>
</p>

![Accora](docs/accora.svg)

<h1 align="center">Accora</h1>
Mantén separadas tus cuentas de IA del trabajo y personales, y úsalas desde cualquier aplicación de IA de tu PC con Windows. Inicia sesión una vez en Accora con Codex, Claude, Gemini o un modelo local de LM Studio, consulta todos los límites de uso en una pantalla y di «que lo haga Accora» en tu aplicación habitual. DeepSeek también es compatible.

![Cuentas de trabajo y personales con sus límites en una pantalla](docs/overview.png)

## Cómo funciona

1. Añade un perfil para cada IA que uses e inicia sesión una vez.
2. En la página de inicio, pulsa **Presentar a mis aplicaciones** una vez. Accora guarda una breve guía en las carpetas `skills` que leen Claude Code, Codex, GitHub Copilot, OpenCode, Antigravity y Windsurf, y habilita los comandos locales.
3. En un chat nuevo de cualquiera de ellas, escribe «Que lo haga Accora». La aplicación envía los cambios de archivos con `accora edit` y las consultas de solo lectura con `accora run`. El primer comando en una carpeta nueva abre una ventana donde eliges las cuentas del proyecto y lo que pueden hacer; la aplicación solo ve esas. La aplicación debe poder ejecutar comandos en tu PC: en Claude Desktop funciona la pestaña Code, no Chat ni Cowork.

<p align="center"><img src="docs/picker.png" width="400" alt="Elegir las cuentas de un proyecto y sus permisos"></p>

Cada tarea se ejecuta solo en el perfil que la recibió. Si está ocupado o sin cuota, Accora lo indica y nunca pasa el trabajo a otra cuenta. Puedes limitar tu perfil de trabajo a un proyecto de trabajo. Varios perfiles pueden trabajar a la vez en archivos distintos. Si una cuenta está ocupada, la aplicación puede pedir a Accora que espere; la tarea empieza en cuanto queda libre. Para añadir una cuenta más tarde, pídelo en la aplicación y la ventana se abre de nuevo.

Usa solo cuentas a las que tengas derecho y respeta las condiciones de cada proveedor. Accora no rota cuentas ni elude límites.

## Uso de recursos

En reposo, siete procesos, incluido WebView2, usaron unos 177 MB de memoria privada. Accora usó entre 5 y 9 MB de ese total. Una llamada independiente a la CLI usó unos 9 MB.

## Primeros pasos

1. Descarga el ZIP de Windows y `SHA256SUMS.txt` de la [última versión](https://github.com/emregncc7/Accora/releases/latest). Compara el resultado del comando con una copia de confianza de las sumas de verificación.
2. Extrae el ZIP y abre `accora.exe`. Necesitas Windows x64 y Microsoft Edge WebView2. El ejecutable no tiene firma digital.
3. Accora se abre en el idioma de Windows. Puedes cambiarlo en los ajustes. Algunos mensajes de la consola y de los proveedores están en turco o en su idioma original.
4. Pulsa **Añadir perfil** y dale un nombre único a la cuenta. **Guardar e iniciar sesión** abre la ventana del proveedor.
5. En **Proyectos → +**, abre una carpeta existente, crea una subcarpeta vacía o clona un repositorio Git por HTTPS.

```powershell
Get-FileHash .\accora-*-windows-x64.zip -Algorithm SHA256
```

## Cuentas y herramientas

Instala las herramientas necesarias, añádelas a `PATH` y vuelve a abrir Accora.

| Proveedor | Herramienta local | Funciones |
| --- | --- | --- |
| Codex | `codex.exe` | Cuotas, revisión y edición con permiso explícito |
| Claude | `claude.exe` | Cuotas, revisión y edición con permiso explícito |
| Gemini | `agy.exe` | Una sesión local compartida de Google, cuotas y revisión |
| LM Studio | `127.0.0.1:1234` | Servidor local con un modelo cargado |
| DeepSeek | Windows `curl.exe` | API de pago, saldo y edición de los archivos indicados |
| Git | `git.exe` | Opcional para clonar |

Conecta tu perfil de DeepSeek con una [clave de API](https://platform.deepseek.com/) para esta sesión. El chat gratuito no cubre los [costes de la API](https://api-docs.deepseek.com/quick_start/pricing/). Al editar se envía el contenido completo de los archivos indicados.

Usa `--file` para limitar la escritura a archivos concretos. Es obligatorio para editar con LM Studio.

## Privacidad

- Mantén privada la carpeta `%LOCALAPPDATA%\Accora`. La base de datos contiene rutas de proyectos y datos de consumo. Las herramientas de los proveedores pueden guardar credenciales e historial. Accora no guarda el texto de los mensajes en SQLite.
- Accora no envía telemetría propia. El inicio de sesión, las consultas de cuotas, las tareas de IA y la clonación de repositorios pueden contactar con servicios externos. Incluso una revisión de solo lectura puede enviar código al proveedor.
- Los comandos locales están desactivados inicialmente. Si los habilitas, otros procesos de la misma cuenta de Windows podrán usarlos desde las carpetas autorizadas.
- Las cuentas solo escriben dentro de la carpeta del proyecto. Puedes cambiar sus permisos cuando quieras en los permisos del proyecto. Para editar archivos existentes, el perfil también necesita ese permiso. Si las cuentas pueden ejecutar comandos, los filtros tienen límites y Codex puede borrar archivos del proyecto.

## Compilar desde el código fuente

Necesitas Rust estable para Windows x64 MSVC, Microsoft C++ Build Tools, Windows SDK y WebView2. El script trabaja sin conexión con la caché de Cargo. Consulta la [guía en inglés](README.md#build-from-source) para la descarga inicial.

```powershell
.\build.cmd test
.\build.cmd release
```

[Licencia MIT](LICENSE) · El paquete de Windows incluye avisos de las dependencias.
