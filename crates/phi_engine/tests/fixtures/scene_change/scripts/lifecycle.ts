import type { Component } from 'phi-engine/scene';

/** The onDestroy() count of each counted component that started, in all scenes. */
export const destroyCounts = new Map<Component, number>();
