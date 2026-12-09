// @ts-nocheck: fixtures call names that are never declared.
export function List({ items }: { items: Item[] }) {
  return (
    <ul>
      {items.map((item) => (item.visible ? <li key={item.id}>{label(item)}</li> : null))}
    </ul>
  );
}
