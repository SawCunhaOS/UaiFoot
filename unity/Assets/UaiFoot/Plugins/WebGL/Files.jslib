// What the browser build needs of the page (E08-04 to E08-08): a file out, a file in, the clipboard, whether the
// tab keeps anything and a reload. Nothing here talks to any server.
mergeInto(LibraryManager.library, {
    UaiFootDownload: function (namePointer, dataPointer, length) {
        var link = document.createElement("a");
        link.href = URL.createObjectURL(new Blob([HEAPU8.slice(dataPointer, dataPointer + length)]));
        link.download = UTF8ToString(namePointer);
        link.click();
        setTimeout(function () { URL.revokeObjectURL(link.href); }, 10000);
    },

    UaiFootCopy: function (textPointer) {
        var text = UTF8ToString(textPointer);
        if (navigator.clipboard) {
            navigator.clipboard.writeText(text).catch(function (error) { console.warn("UaiFoot: not copied", error); });
        }
    },

    // A real file button over the game: the browser only opens its file window from a click of its own.
    UaiFootPickFile: function () {
        if (Module.uaiFootPicker) {
            Module.uaiFootPicker.remove();
        }
        if (document.fullscreenElement) {
            document.exitFullscreen();
        }
        Module.uaiFootPicked = null;
        Module.uaiFootPickState = -1;
        var cover = document.createElement("div");
        cover.style.cssText = "position:fixed;inset:0;z-index:1000;display:flex;align-items:center;justify-content:center;background:rgba(8,34,47,.85)";
        var box = document.createElement("div");
        box.style.cssText = "background:#fbf4d8;color:#08222f;padding:24px;font:18px sans-serif;display:flex;flex-direction:column;gap:16px;max-width:90vw";
        var words = document.createElement("div");
        words.textContent = "Escolha o arquivo do save (.uaisave)";
        var input = document.createElement("input");
        input.type = "file";
        input.accept = ".uaisave";
        var cancel = document.createElement("button");
        cancel.textContent = "Cancelar";
        function close(state) {
            Module.uaiFootPickState = state;
            cover.remove();
            Module.uaiFootPicker = null;
        }
        cancel.onclick = function () { close(-2); };
        input.onchange = function () {
            var file = input.files[0];
            if (!file) {
                return;
            }
            // far larger than any save: not worth reading
            if (file.size > 4194304) {
                close(-3);
                return;
            }
            var reader = new FileReader();
            reader.onload = function () {
                Module.uaiFootPicked = new Uint8Array(reader.result);
                close(Module.uaiFootPicked.length);
            };
            reader.onerror = function () { close(-3); };
            reader.readAsArrayBuffer(file);
        };
        box.appendChild(words);
        box.appendChild(input);
        box.appendChild(cancel);
        cover.appendChild(box);
        document.body.appendChild(cover);
        Module.uaiFootPicker = cover;
    },

    // -1 still choosing, -2 cancelled, -3 unreadable or too large, otherwise the length
    UaiFootPickState: function () {
        return Module.uaiFootPickState === undefined ? -2 : Module.uaiFootPickState;
    },

    UaiFootPickRead: function (pointer) {
        HEAPU8.set(Module.uaiFootPicked, pointer);
        Module.uaiFootPicked = null;
    },

    // 0 still asking, 1 keeps files, 2 does not (some private tabs refuse IndexedDB)
    UaiFootStorageProbe: function () {
        Module.uaiFootStorage = 0;
        try {
            var request = indexedDB.open("uaifoot-probe");
            request.onsuccess = function () {
                Module.uaiFootStorage = 1;
                request.result.close();
            };
            request.onerror = function () { Module.uaiFootStorage = 2; };
        } catch (error) {
            Module.uaiFootStorage = 2;
        }
    },

    UaiFootStorageState: function () {
        return Module.uaiFootStorage || 0;
    },

    UaiFootReload: function () {
        location.reload();
    },

    // The rest reads window.uaifoot, which offline.js fills; a page without it (an older one) answers "nothing".
    $uaiFootText: function (text) {
        var size = lengthBytesUTF8(text) + 1;
        var pointer = _malloc(size);
        stringToUTF8(text, pointer, size);
        return pointer;
    },
    $uaiFootText__deps: ["malloc"],

    UaiFootPageVersion__deps: ["$uaiFootText"],
    UaiFootPageVersion: function () {
        return uaiFootText(window.uaifoot && window.uaifoot.version || "");
    },

    UaiFootUpdateReady__deps: ["$uaiFootText"],
    UaiFootUpdateReady: function () {
        return uaiFootText(window.uaifoot && window.uaifoot.update || "");
    },

    UaiFootOffline: function () {
        return window.uaifoot ? window.uaifoot.offline : -1;
    },

    UaiFootInstall: function () {
        return window.uaifoot ? window.uaifoot.install : 0;
    },

    UaiFootAskInstall: function () {
        if (window.uaifoot) {
            window.uaifoot.ask();
        }
    },

    // A save still on its way to IndexedDB goes first; after 5 s the version is not changed.
    UaiFootApplyUpdate: function () {
        Module.uaiFootApplyFailed = 0;
        var tries = 50;
        (function wait() {
            if (!window.uaifoot) {
                location.reload();
            } else if (!Module.uaiFootSyncing) {
                window.uaifoot.apply();
            } else if (--tries > 0) {
                setTimeout(wait, 100);
            } else {
                Module.uaiFootApplyFailed = 1;
            }
        })();
    },

    // true once, after an update that gave up
    UaiFootApplyFailed: function () {
        var failed = Module.uaiFootApplyFailed || 0;
        Module.uaiFootApplyFailed = 0;
        return failed;
    },

    UaiFootOnline: function () {
        return navigator.onLine === false ? 0 : 1;
    },

    // 0 unknown, 1 yes, 2 no
    UaiFootKeepStorage: function () {
        if (navigator.storage && navigator.storage.persist) {
            navigator.storage.persist().then(function (kept) { Module.uaiFootKept = kept ? 1 : 2; })
                .catch(function (error) { console.warn("UaiFoot: storage not kept", error); });
        }
    },

    UaiFootStorageKept: function () {
        return Module.uaiFootKept || 0;
    }
});
