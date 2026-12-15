import { sync } from '../platform/native.ts';

export type Args = Record<string, string | number>;

export class Translations {
  private readonly handle: number;
  readonly locale: string;

  constructor(folder: string) {
    ({ handle: this.handle, locale: this.locale } = sync<{ handle: number; locale: string }>('translations', folder));
  }

  has(id: string): boolean {
    return sync<boolean>('hasMessage', [this.handle, id]);
  }

  t(id: string, args?: Args): string {
    return sync<string>('translate', [this.handle, id, args ?? null]);
  }

  forget(): void {
    sync('forgetTranslations', this.handle);
  }
}
