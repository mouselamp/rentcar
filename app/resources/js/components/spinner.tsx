import { Icon } from './icon';

export function Spinner({ size }: { size?: number }) {
    return <Icon name="loader-circle" size={size} className="motion-safe:animate-spin" />;
}
