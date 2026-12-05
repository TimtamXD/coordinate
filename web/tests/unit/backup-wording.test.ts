import { addsLine, isTooBigToRestore, lastBackupLine, thingsCount } from "../../src/backup/backupWording";

const TODAY = "2026-12-05";

describe("the last backup line", () => {
  it("says there's no backup yet and asks for one", () => {
    expect(lastBackupLine({ last_backup_at: null, downloaded_by: null }, TODAY)).toEqual({ title: "No backup yet", detail: "Download one and keep it somewhere safe", isOverdue: false });
  });

  it("gives the day, time and who downloaded it", () => {
    expect(lastBackupLine({ last_backup_at: "2026-12-05T19:40:00", downloaded_by: "Alex" }, TODAY)).toEqual({ title: "Last backup 5 Dec, 7:40pm", detail: "Downloaded by Alex", isOverdue: false });
  });

  it("still gives the day when the person who downloaded it has left", () => {
    expect(lastBackupLine({ last_backup_at: "2026-12-02T08:05:00", downloaded_by: null }, TODAY).detail).toBe("Downloaded by someone who has left");
  });

  it("nudges once a backup is over 30 days old", () => {
    expect(lastBackupLine({ last_backup_at: "2026-10-25T19:40:00", downloaded_by: "Alex" }, TODAY)).toEqual({ title: "Last backup 25 Oct, 41 days ago", detail: "Worth downloading a fresh one", isOverdue: true });
  });

  it("does not nudge at exactly 30 days", () => {
    expect(lastBackupLine({ last_backup_at: "2026-11-05T09:00:00", downloaded_by: "Alex" }, TODAY).isOverdue).toBe(false);
  });
});

describe("counting what a restore adds", () => {
  it.each([
    [1, "1 thing"],
    [19, "19 things"],
  ])("%i reads “%s”", (count, words) => {
    expect(thingsCount(count)).toBe(words);
  });

  it("lists only the lists that get something", () => {
    expect(addsLine({ chores: 4, fridge_and_house: 10, shopping: 0 })).toBe("4 chores · 10 fridge & house");
  });

  it("says one chore, not one chores", () => {
    expect(addsLine({ chores: 1, fridge_and_house: 0, shopping: 2 })).toBe("1 chore · 2 shopping");
  });
});

describe("file size", () => {
  it.each([
    [25 * 1024 * 1024, false],
    [25 * 1024 * 1024 + 1, true],
  ])("a file of %i bytes is too big: %s", (bytes, isTooBig) => {
    expect(isTooBigToRestore(bytes)).toBe(isTooBig);
  });
});
