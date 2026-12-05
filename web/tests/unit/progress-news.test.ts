import { progressNews } from "../../src/games/progressNews";
import { aProgress, anEarnedSticker } from "./support/progressBuilders";

describe("news from the household's games", () => {
  it("says nothing when nothing new was earned", () => {
    // Arrange
    const progress = aProgress({ stickers: [anEarnedSticker("first_chore", "First chore")] });

    // Act
    const news = progressNews(progress, { stickers: ["first_chore"], treatWeeks: [] });

    // Assert
    expect(news.messages).toEqual([]);
    expect(news.isTreatNew).toBe(false);
  });

  it("announces each newly earned sticker by name", () => {
    // Arrange
    const progress = aProgress({ stickers: [anEarnedSticker("first_chore", "First chore"), anEarnedSticker("tag_team", "Tag team")] });

    // Act
    const news = progressNews(progress, { stickers: ["first_chore"], treatWeeks: [] });

    // Assert
    expect(news.messages).toEqual(["New sticker: Tag team"]);
  });

  it("quietly counts stickers already earned the first time the book is opened", () => {
    // Arrange
    const progress = aProgress({ stickers: [anEarnedSticker("first_chore", "First chore"), anEarnedSticker("ten_chores", "10 chores")] });

    // Act
    const news = progressNews(progress, null);

    // Assert
    expect(news.messages).toEqual(["Your sticker book has 2 stickers already"]);
  });

  it("says nothing on a first visit with an empty sticker book", () => {
    // Act
    const news = progressNews(aProgress({}), null);

    // Assert
    expect(news.messages).toEqual([]);
  });

  it("cheers the treat once in the week it is earned", () => {
    // Arrange
    const progress = aProgress({ treat: "Pizza night", earnedAt: "2026-12-05T20:00:00" });

    // Act
    const first = progressNews(progress, { stickers: [], treatWeeks: [] });
    const again = progressNews(progress, first.nextSeen);

    // Assert
    expect(first.messages).toEqual(["You did it. Enjoy Pizza night."]);
    expect(first.isTreatNew).toBe(true);
    expect(again.isTreatNew).toBe(false);
    expect(again.messages).toEqual([]);
  });

  it("remembers what was announced so it is not said twice", () => {
    // Arrange
    const progress = aProgress({ stickers: [anEarnedSticker("first_chore", "First chore")] });

    // Act
    const first = progressNews(progress, { stickers: [], treatWeeks: [] });
    const again = progressNews(progress, first.nextSeen);

    // Assert
    expect(again.messages).toEqual([]);
  });
});
