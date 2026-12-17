export const ownershipLabels: Record<string, string> = {
    private: 'Pribadi',
    investor: 'Investor',
    partnership: 'Kemitraan',
};

export function ownershipLabel(value: string): string {
    return ownershipLabels[value] ?? value;
}
