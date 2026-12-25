'use strict';

const readEnv = (name) => {
  const ptrVal = new NativeFunction(
    Module.getGlobalExportByName('getenv'),
    'pointer',
    ['pointer'],
  )(Memory.allocUtf8String(name));
  return ptrVal.isNull() ? null : ptrVal.readUtf8String();
};

rpc.exports = {
  bootstrap() {
    const home = readEnv('HOME');
    let foundationHome = null;
    const homeFn = Module.findGlobalExportByName('NSHomeDirectory');
    if (homeFn !== null) {
      const object = new NativeFunction(homeFn, 'pointer', [])();
      const selector = new NativeFunction(
        Module.getGlobalExportByName('sel_registerName'),
        'pointer',
        ['pointer'],
      )(Memory.allocUtf8String('UTF8String'));
      const chars = new NativeFunction(
        Module.getGlobalExportByName('objc_msgSend'),
        'pointer',
        ['pointer', 'pointer'],
      )(object, selector);
      foundationHome = chars.isNull() ? null : chars.readUtf8String();
    }
    const unset = new NativeFunction(
      Module.getGlobalExportByName('unsetenv'),
      'int',
      ['pointer'],
    );
    unset(Memory.allocUtf8String('DYLD_INSERT_LIBRARIES'));
    return {
      pid: Process.id,
      executable: Process.mainModule.path,
      home,
      foundationHome,
      dyld: readEnv('DYLD_INSERT_LIBRARIES'),
    };
  },
};
