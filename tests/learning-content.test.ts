import { describe, expect, it } from "vitest";
import { learningModules } from "../src/content/learning";
import { roadmap } from "../src/content/roadmap";

const supportedLabs = new Set(["sha256", "merkle", "pow", "network", "utxo", "economics", "lightning"]);

describe("Bitcoin learning curriculum", () => {
  it("contains six modules with three lessons each", () => {
    expect(learningModules).toHaveLength(6);
    for (const module of learningModules) expect(module.topics).toHaveLength(3);
  });

  it("uses unique lesson ids and supported lab links", () => {
    const ids = learningModules.flatMap(module => module.topics.map(topic => topic.id));
    expect(new Set(ids).size).toBe(ids.length);
    for (const topic of learningModules.flatMap(module => module.topics)) {
      expect(supportedLabs.has(topic.lab)).toBe(true);
    }
  });

  it("provides a complete learning and practice structure for every lesson", () => {
    for (const module of learningModules) {
      expect(module.intro.trim().length).toBeGreaterThan(20);
      for (const topic of module.topics) {
        expect(topic.objective.trim()).not.toBe("");
        expect(topic.explanation.trim().length).toBeGreaterThan(70);
        expect(topic.keyPoints.length).toBeGreaterThanOrEqual(3);
        expect(topic.steps.length).toBeGreaterThanOrEqual(3);
        expect(topic.observe.trim()).not.toBe("");
      }
    }
  });
  it("keeps the navigation roadmap aligned with the learning curriculum", () => {
    expect(roadmap.map(module => module.id)).toEqual(learningModules.map(module => module.id));
    for (const module of roadmap) {
      const curriculumModule = learningModules.find(item => item.id === module.id);
      expect(curriculumModule?.title).toBe(module.title);
      expect(module.labs.length).toBeGreaterThan(0);
    }
  });

});