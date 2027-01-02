// Writes Unity's in-memory files to IndexedDB (SaveStore.Sync). One write at a time: a request that arrives while
// one is running asks for one more at the end.
mergeInto(LibraryManager.library, {
    UaiFootSyncSaves: function () {
        if (Module.uaiFootSyncing) {
            Module.uaiFootSyncAgain = true;
            return;
        }
        var run = function () {
            Module.uaiFootSyncing = true;
            Module.uaiFootSyncAgain = false;
            FS.syncfs(false, function (error) {
                if (error) {
                    console.error("UaiFoot: the save did not reach IndexedDB", error);
                }
                if (Module.uaiFootSyncAgain) {
                    run();
                } else {
                    Module.uaiFootSyncing = false;
                }
            });
        };
        run();
    }
});
