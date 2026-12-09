/** A choice on a summon or clean-up page: a rune that lights up when chosen, and the whole row with it. */
export default function RuneOption({
    checked,
    onChange,
    danger = false,
    children,
}: {
    checked: boolean;
    onChange: (checked: boolean) => void;
    danger?: boolean;
    children: React.ReactNode;
}) {
    return (
        <label className={`fx-rune-option ${danger ? 'fx-rune-danger' : ''}`}>
            <input type="checkbox" checked={checked} onChange={(event) => onChange(event.target.checked)} />
            <span className="flex min-w-0 flex-1 flex-col gap-0.5">{children}</span>
        </label>
    );
}
