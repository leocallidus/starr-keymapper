const normalize = (s) => s.toLowerCase().replaceAll("ё", "е");
export function search(index, query) {
  const q = normalize(query.trim());
  if (!q) return [];
  return index
    .flatMap((item) => {
      const text = normalize(item.text);
      const inTitle = normalize(item.title).includes(q);
      const pos = text.indexOf(q);
      if (pos === -1 && !inTitle) return [];
      const score =
        (inTitle ? 2000 : 0) +
        Math.min(text.split(q).length, 10) * 20 -
        Math.min(pos, 800) / 10;
      const start = Math.max(pos - 30, 0);
      return [
        {
          ...item,
          score,
          excerpt:
            (start ? "…" : "") + item.text.slice(start, start + 124) + "…",
        },
      ];
    })
    .sort((a, b) => b.score - a.score)
    .slice(0, 10);
}
