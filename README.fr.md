<p align="center">
  <a href="README.md">English</a> &nbsp; · &nbsp; <a href="README.tr.md">Türkçe</a> &nbsp; · &nbsp; <a href="README.de.md">Deutsch</a> &nbsp; · &nbsp; <a href="README.es.md">Español</a> &nbsp; · &nbsp; <strong>Français</strong>
</p>

![Accora](docs/accora.svg)

<h1 align="center">Accora</h1>
<p align="center"><strong>Choisissez le compte d’IA adapté à chaque projet.</strong></p>

Accora regroupe vos comptes personnels et professionnels sur un PC Windows. Choisissez un profil par son nom, attribuez-le à un rôle ou laissez Accora sélectionner un compte selon les quotas disponibles. L’aperçu permet de découvrir 12 profils fictifs sans vous connecter.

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

| Fournisseur | Outil local | Fonctions |
| --- | --- | --- |
| Codex | `codex.exe` | Quotas, analyse et modification sur autorisation explicite |
| Claude | `claude.exe` | Quotas, analyse et gestionnaire facultatif |
| Gemini | `agy.exe` | Une session Google locale partagée, quotas et analyse |
| DeepSeek | Windows `curl.exe` | API payante, solde et questions directes en texte |

Dans **Autorisations du profil**, choisissez la lecture, la modification, la création et le terminal séparément. Activez aussi **Écrire des fichiers** pour le projet. Claude, Gemini et Codex écrivent uniquement via **Appliquer aux fichiers**, `edit` ou `manage --edit`. Utilisez `--file` pour limiter les chemins modifiables.

Accora n’installe aucun outil. La sélection automatique exige des mesures récentes des quotas sur cinq heures et sur une semaine. Un compte épinglé reste affecté à son rôle même si son quota est épuisé. Le mode Fast peut augmenter la consommation.

Le vert indique une mesure des 15 dernières minutes, le jaune une mesure ancienne, le rouge un quota épuisé ou une erreur et le gris des données manquantes. Avant la tâche, Accora vérifie les mesures périmées des comptes concernés.

Enregistrez un profil DeepSeek et associez une clé API pour cette session dans les détails. Le chat gratuit ne couvre pas [les frais de l’API](https://api-docs.deepseek.com/quick_start/pricing/). Confirmez chaque message payant. Seul le texte actuel est envoyé, sans fichier ni historique. Tests hors ligne uniquement.

## Analyser du code

> Vérifie comment la fonction de lecture des dates traite le 29 février. Signale les tests manquants sans modifier les fichiers.

Choisissez un profil dans le terminal du projet. Un autre profil Claude peut servir de gestionnaire et sélectionner des extraits à partir des noms de fichiers et de symboles. Les deux profils consomment des tokens. Si vous connaissez déjà la fonction, délimitez manuellement le périmètre.

## Confidentialité

- Gardez le dossier `%LOCALAPPDATA%\Accora` privé. La base contient les chemins des projets et les données de consommation. Les outils des fournisseurs peuvent conserver des identifiants et un historique.
- Accora n’envoie pas de télémétrie propre. La connexion, les quotas, les tâches d’IA et le clonage Git peuvent solliciter des services externes. Même en lecture seule, du code peut être transmis au fournisseur.
- Les commandes locales sont désactivées par défaut. Si vous les autorisez, d’autres processus du même compte Windows pourront les utiliser depuis les dossiers approuvés.

## Compiler les sources

Prévoyez Rust stable pour Windows x64 MSVC, Microsoft C++ Build Tools, Windows SDK et WebView2. Le script utilise le cache Cargo hors ligne. Consultez le [guide en anglais](README.md#build-from-source) pour le premier téléchargement.

```powershell
.\build.cmd test
.\build.cmd release
```

[Licence MIT](LICENSE) · Le paquet Windows contient les avis de licence des dépendances.
