export const Panel = ({ user }) => {
  const [open, setOpen] = useState(false);

  useEffect(() => {
    if (open) {
      track(user?.id);
    }
  }, [open]);

  return <Box open={open} onToggle={() => setOpen(!open)} />;
};
