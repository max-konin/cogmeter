// An ES module.
export default async function load(url) {
  const response = await fetch(url);

  if (!response.ok) {
    throw new Error(response.statusText);
  }

  return response.json();
}

export const names = (users) => users.filter((u) => u.active).map((u) => u.name ?? "none");
