import { greeting } from "../../src/home/greeting";

describe("the home page greeting", () => {
  it("says morning before midday", () => {
    expect(greeting(9, ["Alex", "Sam"])).toBe("Morning, Alex and Sam");
  });

  it("says afternoon after midday", () => {
    expect(greeting(14, ["Alex"])).toBe("Afternoon, Alex");
  });

  it("says evening from six", () => {
    expect(greeting(18, ["Alex", "Sam", "Jo"])).toBe("Evening, Alex, Sam and Jo");
  });

  it("says hello when nobody is set up yet", () => {
    expect(greeting(9, [])).toBe("Morning");
  });
});
