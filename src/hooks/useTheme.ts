import { useState, useEffect } from 'react';
import { themeManager, Theme } from '../services/ThemeManager';

export function useTheme() {
    const [theme, setTheme] = useState<Theme>(themeManager.getTheme());

    useEffect(() => {
        // Simple polling or event listener could go here if we had one
        // For now, since we only toggle from UI, this is fine
        const handleStorage = () => {
            setTheme(themeManager.getTheme());
        };

        window.addEventListener('storage', handleStorage);
        return () => window.removeEventListener('storage', handleStorage);
    }, []);

    const toggleTheme = () => {
        const newTheme = themeManager.toggleTheme();
        setTheme(newTheme);
    };

    return { theme, toggleTheme };
}
