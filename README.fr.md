<p align="center">
  <a href="README.md">English</a> &nbsp; · &nbsp; <a href="README.tr.md">Türkçe</a> &nbsp; · &nbsp; <a href="README.de.md">Deutsch</a> &nbsp; · &nbsp; <a href="README.es.md">Español</a> &nbsp; · &nbsp; <strong>Français</strong>
</p>

![Accora](docs/accora.svg)

<h1 align="center">Accora</h1>
Gardez vos comptes d’IA professionnels et personnels séparés et utilisez-les depuis toute application d’IA de votre PC Windows. Connectez-vous une fois dans Accora à Codex, Claude, Gemini ou à un modèle LM Studio local, consultez toutes les limites d’utilisation sur un seul écran, puis dites « Confie ça à Accora » dans votre application habituelle. DeepSeek est également pris en charge.

## Fonctionnement

1. Ajoutez un profil pour chaque IA que vous utilisez et connectez-vous une fois.
2. Sur la page d’accueil, cliquez une fois sur **Présenter à mes applications**. Accora ajoute une courte notice aux dossiers `skills` que lisent Claude Code, Codex, GitHub Copilot, OpenCode, Antigravity et Windsurf, et active les commandes locales.
3. Dans une nouvelle conversation de l’une d’elles, écrivez « Confie ça à Accora ». L’application transmet les modifications de fichiers via `accora edit` et les demandes en lecture seule via `accora run`. La première commande dans un nouveau dossier ouvre une fenêtre où vous choisissez les comptes du projet et leurs droits ; l’application ne voit que ceux-là. L’application doit pouvoir exécuter des commandes sur votre PC : dans Claude Desktop, l’onglet Code convient, pas Chat ni Cowork.

Une tâche s’exécute uniquement sur le profil qui l’a reçue. S’il est occupé ou à court de quota, Accora le signale et ne transmet jamais le travail à un autre compte. Vous pouvez limiter votre profil professionnel à un projet professionnel. Plusieurs profils peuvent travailler en parallèle sur des fichiers différents.

## Consommation de ressources

Au repos, sept processus, dont WebView2, ont utilisé environ 177 Mo de mémoire privée, dont 5 à 9 Mo pour Accora. Un appel distinct en ligne de commande a utilisé environ 9 Mo.

## Prise en main

1. Dans **Releases**, téléchargez `accora-0.2.0-windows-x64.zip` et `SHA256SUMS.txt`. Comparez le résultat de la commande avec une copie fiable des sommes de contrôle.
2. Extrayez le ZIP et lancez `accora.exe`. Windows x64 et Microsoft Edge WebView2 sont requis. L’exécutable n’est pas signé.
3. Dans **Ayarlar → Dil / Language**, choisissez **Français** et cliquez sur **Kaydet**. Certains messages du terminal et des fournisseurs restent dans leur langue d’origine.
4. Cliquez sur **Ajouter un profil** et donnez un nom unique au compte. **Enregistrer et se connecter** ouvre la fenêtre du fournisseur.
5. Dans **Projets → +**, ouvrez un dossier existant, créez un sous-dossier vide ou clonez un dépôt Git via HTTPS.

```powershell
Get-FileHash .\accora-0.2.0-windows-x64.zip -Algorithm SHA256
```

## Comptes et outils

Installez les outils nécessaires, ajoutez-les au `PATH` et relancez Accora.

| Fournisseur | Outil local | Fonctions |
| --- | --- | --- |
| Codex | `codex.exe` | Quotas, analyse et modification sur autorisation explicite |
| Claude | `claude.exe` | Quotas, analyse et modification sur autorisation explicite |
| Gemini | `agy.exe` | Une session Google locale partagée, quotas et analyse |
| LM Studio | `127.0.0.1:1234` | Serveur local avec un modèle chargé |
| DeepSeek | Windows `curl.exe` | API payante, solde et modification des fichiers indiqués |
| Git | `git.exe` | Facultatif pour le clonage |

Associez une [clé API](https://platform.deepseek.com/) à votre profil DeepSeek pour cette session. Le chat gratuit ne couvre pas les [frais d’API](https://api-docs.deepseek.com/quick_start/pricing/). Lors des modifications, le contenu intégral des fichiers indiqués est transmis.

Utilisez `--file` pour limiter l’écriture à certains fichiers. Cette option est obligatoire pour modifier des fichiers avec LM Studio.

## Confidentialité

- Gardez le dossier `%LOCALAPPDATA%\Accora` privé. La base contient les chemins des projets et les données de consommation. Les outils des fournisseurs peuvent conserver des identifiants et un historique. Accora ne stocke pas le texte des messages dans SQLite.
- Accora n’envoie pas de télémétrie propre. La connexion, les quotas, les tâches d’IA et le clonage Git peuvent solliciter des services externes. Même en lecture seule, du code peut être transmis au fournisseur.
- Les commandes locales sont désactivées par défaut. Si vous les autorisez, d’autres processus du même compte Windows pourront les utiliser depuis les dossiers approuvés.
- Vérifiez l’accès des applications de bureau et les droits d’écriture dans les autorisations du projet. Le profil doit aussi pouvoir écrire. Les paramètres permettent d’accorder tous les droits aux nouveaux projets et profils, y compris l’exécution de commandes et l’installation de paquets. Avec tous les droits, les filtres de commandes ont leurs limites et Codex peut supprimer des fichiers du projet.

## Compiler les sources

Prévoyez Rust stable pour Windows x64 MSVC, Microsoft C++ Build Tools, Windows SDK et WebView2. Le script utilise le cache Cargo hors ligne. Consultez le [guide en anglais](README.md#build-from-source) pour le premier téléchargement.

```powershell
.\build.cmd test
.\build.cmd release
```

[Licence MIT](LICENSE) · Le paquet Windows contient les avis de licence des dépendances.
