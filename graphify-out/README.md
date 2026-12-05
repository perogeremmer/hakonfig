# graphify-out

Knowledge graph untuk repo ini, dibuat dengan [graphify](https://graphify.com).
Hanya dua file di sini yang di-commit:

| File | Isi |
|---|---|
| `GRAPH_REPORT.md` | Laporan terbaca manusia: corpus check, ringkasan, 81 komunitas bernama, god nodes, surprising connections, pertanyaan yang disarankan |
| `README.md` | Halaman ini |

Sisanya (`graph.json`, `graph.html`, `cache/`, `manifest.json`) sengaja diabaikan
`.gitignore` karena berubah setiap kali kode berubah dan ukurannya beberapa MB.
Bangun ulang saat dibutuhkan:

```bash
graphify .            # bangun penuh (~10 menit; AST + semantic untuk dokumen)
graphify . --update   # hanya file baru/berubah, memakai manifest
graphify query "bagaimana apply_edit memutuskan rekonsiliasi enabledModels?"
```

Snapshot terakhir (commit `f8fe533`, v1.0.1): **1840 nodes · 4860 edges ·
97 komunitas** (81 diberi nama), 92% EXTRACTED / 8% INFERRED.
