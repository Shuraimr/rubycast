# Görev 07 · Her dal GitHub'da derlensin

> Kabuk komutları kapalı. Derleme yok. Yalnızca aşağıdaki dosyayı düzenle.
> Önce `CLAUDE.md`'deki "Ne okunur" tablosuna bak; bu görev için yalnızca `.github/workflows/derle.yml` açılır.

## Neden

İşler artık ayrı dallarda (her görev bir dal + worktree) yürüyor. Kullanıcı her dalın paketini indirip denemek istiyor;
şu an yalnızca `main` derleniyor.

## Yapılacak (`.github/workflows/derle.yml`)

1. `on.push.branches: [main]` yerine bütün dallar: `["**"]`. `paths-ignore` aynen kalsın.
2. `pull_request:` tetiğini kaldır: aynı repodaki dal için push zaten derliyor, ikisi birden aynı işi iki kez yapar (runner dakikası).
3. Yapıt adı commit'le birlikte dalı da göstersin: `rubycast-linux-<dal>-<kısa sha>`. Dal adındaki `/` yapıt adında sorun çıkarır,
   `-`'ye çevir (ör. bir adım `run:` ile `echo "AD=..." >> "$GITHUB_ENV"`; `github.ref_name` ve `github.sha`'nın ilk 7 hanesi).
4. `concurrency` grubu zaten `github.ref` ile: dokunma.
5. Değişen her yere kısa yorum: önce İngilizce, sonra Türkçe, "neden"i anlatır (dosyadaki mevcut stil).

## Bitti sayılır

- YAML geçerli, başka adım değişmemiş.
- Türkçe kısa özet: ne değişti, emin olmadığın nokta.
