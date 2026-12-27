// @ts-nocheck: fixtures call names that are never declared.
// Moved to another folder and grown so much that git reports a delete and an
// add. The two are paired by the file name: only the growth is counted.
export function sort(mail: Mail) {
  const newest = mail.items.toSorted(byDate);

  for (const item of newest) {
    if (item.spam) {
      drop(item);
    } else if (item.old) {
      store(item);
    }
  }

  return newest.slice(0, mail.pageSize);
}

export function purge(mail: Mail) {
  while (mail.full) {
    remove(mail.oldest);
  }
}

export function restore(mail: Mail, id: string) {
  const item = find(mail.archive, id);

  if (!item) {
    throw new Missing(id);
  }

  mail.items.push(item);
}
