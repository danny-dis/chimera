import { search } from './search.js';
export function handleSearch(query, records) {
  return search(query, records);
}
// Deliberately unresolved input: the external service is not part of this fixture.
export async function remoteSearch(query) {
  return fetch('/api/search?q=' + encodeURIComponent(query));
}
