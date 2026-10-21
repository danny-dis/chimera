export function search(query, records) {
  if (typeof query !== 'string') throw new TypeError('query must be a string');
  const needle = query.toLowerCase();
  return records.filter(record => record.title.toLowerCase().includes(needle));
}
