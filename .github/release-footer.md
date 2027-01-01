
### Download

Download **truck-save-editor-{version}-windows-x64.exe** below and run it. It runs on Windows 10 and 11 with nothing to install; put it wherever you like.

Windows may show "Windows protected your PC" at first, because the app isn't code-signed yet. Choose **More info**, then **Run anyway**.

Every save is backed up before it's written, and Backups puts one back. While the game runs, the editor only saves what the game will read, and says why when it can't.

### Check the download

`SHA256SUMS.txt` has the .exe's SHA-256 checksum. With the [GitHub CLI](https://cli.github.com/) you can also check that a file was built from this repository by its release workflow:

```
gh attestation verify truck-save-editor-{version}-windows-x64.exe --repo {repository}
```

### Support the creator

The editor is free. If it's been useful, you can leave a tip on [Buy Me a Coffee](https://buymeacoffee.com/mozzy).
