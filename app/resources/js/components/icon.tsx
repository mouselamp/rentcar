import {
    ArrowUpDown,
    Calendar,
    Car,
    ChartColumn,
    Check,
    ChevronDown,
    ChevronLeft,
    ChevronRight,
    ChevronUp,
    ChevronsUpDown,
    CircleAlert,
    CircleCheck,
    Ellipsis,
    Eye,
    EyeOff,
    FileChartColumn,
    FileDown,
    FileSpreadsheet,
    FileText,
    Filter,
    Inbox,
    Info,
    KeyRound,
    Landmark,
    LayoutDashboard,
    LoaderCircle,
    Lock,
    LogOut,
    Menu,
    Moon,
    PanelLeft,
    Pencil,
    Plus,
    Search,
    Sun,
    Table2,
    Trash2,
    TrendingDown,
    TrendingUp,
    TriangleAlert,
    User,
    X,
} from 'lucide-react';

const icons = {
    'arrow-up-down': ArrowUpDown,
    calendar: Calendar,
    car: Car,
    'chart-column': ChartColumn,
    check: Check,
    'chevron-down': ChevronDown,
    'chevron-left': ChevronLeft,
    'chevron-right': ChevronRight,
    'chevron-up': ChevronUp,
    'chevrons-up-down': ChevronsUpDown,
    'circle-alert': CircleAlert,
    'circle-check': CircleCheck,
    ellipsis: Ellipsis,
    eye: Eye,
    'eye-off': EyeOff,
    'file-chart-column': FileChartColumn,
    'file-down': FileDown,
    'file-spreadsheet': FileSpreadsheet,
    'file-text': FileText,
    filter: Filter,
    inbox: Inbox,
    info: Info,
    'key-round': KeyRound,
    landmark: Landmark,
    'layout-dashboard': LayoutDashboard,
    'loader-circle': LoaderCircle,
    lock: Lock,
    'log-out': LogOut,
    menu: Menu,
    moon: Moon,
    'panel-left': PanelLeft,
    pencil: Pencil,
    plus: Plus,
    search: Search,
    sun: Sun,
    'table-2': Table2,
    'trash-2': Trash2,
    'trending-down': TrendingDown,
    'trending-up': TrendingUp,
    'triangle-alert': TriangleAlert,
    user: User,
    x: X,
};

export type IconName = keyof typeof icons;

export interface IconProps {
    name: IconName;
    size?: number;
    strokeWidth?: number;
    label?: string;
    className?: string;
}

export function Icon({ name, size = 16, strokeWidth = 2, label, className }: IconProps) {
    const Graphic = icons[name];
    return (
        <Graphic
            size={size}
            strokeWidth={strokeWidth}
            className={['shrink-0', className].filter(Boolean).join(' ')}
            aria-hidden={label ? undefined : true}
            role={label ? 'img' : undefined}
            aria-label={label}
        />
    );
}
