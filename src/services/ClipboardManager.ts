import { writeText } from '@tauri-apps/plugin-clipboard-manager';

export class ClipboardManager {
  private clearTimer: number | null = null;
  private readonly AUTO_CLEAR_DELAY = 60000; // 60 seconds

  async copy(text: string): Promise<void> {
    try {
      await writeText(text);
      this.startAutoClear();
    } catch (error) {
      throw new Error(`Failed to copy to clipboard: ${error}`);
    }
  }

  private startAutoClear(): void {
    // Cancel any existing timer
    if (this.clearTimer !== null) {
      window.clearTimeout(this.clearTimer);
    }

    // Start new timer
    this.clearTimer = window.setTimeout(async () => {
      try {
        await writeText('');
        this.clearTimer = null;
      } catch (error) {
        console.error('Failed to clear clipboard:', error);
      }
    }, this.AUTO_CLEAR_DELAY);
  }

  cancelAutoClear(): void {
    if (this.clearTimer !== null) {
      window.clearTimeout(this.clearTimer);
      this.clearTimer = null;
    }
  }
}

// Singleton instance
export const clipboardManager = new ClipboardManager();
