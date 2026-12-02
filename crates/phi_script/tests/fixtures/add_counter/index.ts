import { registerComponents } from "../../../../../sdk";
import { StrictSpeed } from "../rejected_entity/StrictSpeed";
import { AddCounter } from "./AddCounter";
import { ThrowOnce } from "./ThrowOnce";

registerComponents({ AddCounter, StrictSpeed, ThrowOnce });
