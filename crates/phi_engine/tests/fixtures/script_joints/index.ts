import { registerComponents } from 'phi-engine/scene';
import { FlatJointRules } from './FlatJointRules';
import { FlatPanelDrone } from './FlatPanelDrone';
import { JointClassReporter } from './JointClassReporter';
import { JointRules } from './JointRules';
import { JointWatcher } from './JointWatcher';
import { LooseJoint } from './LooseJoint';
import { PanelDrone } from './PanelDrone';
import { PrefabPanels } from './PrefabPanels';

registerComponents({
  FlatJointRules,
  FlatPanelDrone,
  JointClassReporter,
  JointRules,
  JointWatcher,
  LooseJoint,
  PanelDrone,
  PrefabPanels,
});
