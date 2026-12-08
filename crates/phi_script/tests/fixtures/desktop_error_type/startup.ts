const error = new RangeError('Setup failed.');
error.stack = 'startup stack';
throw error;
