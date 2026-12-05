export type SpreadsheetList = "chores" | "fridge-and-house" | "shopping";

export interface BackupStatus {
  last_backup_at: string | null;
  downloaded_by: string | null;
}

export interface ListCounts {
  chores: number;
  fridge_and_house: number;
  shopping: number;
}

export interface RestoreSummary {
  from_household: string;
  made_at: string;
  adds: ListCounts;
  already_here: ListCounts;
  people_not_here: string[];
  is_restored: boolean;
}
