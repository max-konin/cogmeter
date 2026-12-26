// JSX in a `.js` file, as React projects write it.
export function List({ items, onPick }) {
  if (items.length === 0) {
    return <Empty />;
  }

  return (
    <ul>
      {items.map((item) => (
        <li key={item.id} onClick={() => onPick(item)}>
          {item.done ? <Done /> : item.title}
        </li>
      ))}
    </ul>
  );
}
