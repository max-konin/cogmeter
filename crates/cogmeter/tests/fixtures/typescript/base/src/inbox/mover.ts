// @ts-nocheck: fixtures call names that are never declared.
// The mail of one user, newest first.
export function sort(mail: Mail) {
  const newest = mail.items.toSorted(byDate);

  return newest.slice(0, mail.pageSize);
}
