import type { BackupStatus, RestoreSummary, SpreadsheetList } from "./backup.types";
import { downloadFile, request, sendFile } from "./client";

export const backups = {
  status: () => request<BackupStatus>("GET", "/api/backup/status"),
  downloadBackup: () => downloadFile("/api/backup"),
  downloadSpreadsheet: (list: SpreadsheetList) => downloadFile(`/api/backup/spreadsheet/${list}`),
  preview: (fileText: string) => sendFile<RestoreSummary>("/api/backup/restore/preview", fileText),
  restore: (fileText: string) => sendFile<RestoreSummary>("/api/backup/restore", fileText),
};
