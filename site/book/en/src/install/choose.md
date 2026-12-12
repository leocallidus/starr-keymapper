# Choose and verify a file

Find your system on the [download page](SITE/#download). Arch uses `.pkg.tar.zst`, Debian uses `.deb` and Fedora uses `.rpm`. AppImage runs from a file and requires a separate service connection. Check the status of the row.

## Verify the download
1. Save the package and open a terminal in its folder.
2. Expand **SHA-256** in the package row.
3. For Arch run the command below. The name must match the downloaded file.

```sh
sha256sum {{arch}}
```

Compare all 64 characters. If they differ, stop and download the file again from the same release. The checksum detects damage during transfer. Keep it with the version. Substitute the corresponding filename for other formats.

Alternatively save **SHA256SUMS** from the same release and run `sha256sum --ignore-missing -c SHA256SUMS`. Look for your exact filename followed by `OK`.
