import { Component, registerComponents } from 'phi-engine/scene';

class ThrowError extends Component {
  public kind = '';

  override onStart(): void {
    switch (this.kind) {
      case 'TypeError': {
        const settings = { speed: 1 };
        Object.freeze(settings);
        settings.speed = 2;
        break;
      }
      case 'RangeError':
        throw new RangeError('Number out of range.');
      case 'ReferenceError':
        throw new ReferenceError('Missing reference.');
      case 'SyntaxError':
        throw new SyntaxError('Invalid syntax.');
      case 'CustomError': {
        const error = new Error('Custom error.');
        error.name = 'CustomError';
        error.stack = '  first frame\n  second frame\n';
        throw error;
      }
      case 'StackMutation': {
        const error = new TypeError('Stack mutation.');
        error.stack = 'original stack\n';
        error.toString = () => {
          error.stack = 'changed stack\n';
          return 'TypeError: Stack mutation.';
        };
        throw error;
      }
      case 'FormatterThrows': {
        const error = new ReferenceError('Original error.');
        error.stack = 'original stack';
        error.toString = () => {
          error.stack = 'changed stack';
          throw new Error('Formatter failed.');
        };
        throw error;
      }
      case 'Error':
        throw new Error('General error.');
      default:
        throw new Error('Unknown fixture kind.');
    }
  }
}

registerComponents({ ThrowError });
