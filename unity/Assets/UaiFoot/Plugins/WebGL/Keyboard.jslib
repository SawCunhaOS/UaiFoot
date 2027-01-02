// A phone only raises its keyboard for a text box of the page itself, touched by a finger. So a tap on a text box of
// the game opens a real one over it; the words go back when the player says OK.
mergeInto(LibraryManager.library, {
    UaiFootTouch: function () {
        return window.matchMedia && matchMedia("(pointer: coarse)").matches ? 1 : 0;
    },

    // device pixels of the game per css pixel of the page, zoom included
    UaiFootPixelRatio: function () {
        var shown = Module.canvas.getBoundingClientRect().width;
        return shown > 0 ? Module.canvas.width / shown : 1;
    },

    UaiFootAsk: function (labelPointer, textPointer, max, multiline) {
        if (Module.uaiFootAsk) {
            Module.uaiFootAsk.remove();
        }
        Module.uaiFootAskState = 0;
        var cover = document.createElement("div");
        // at the top: the keyboard takes the lower half of a phone lying down
        cover.style.cssText = "position:fixed;inset:0;z-index:1000;display:flex;align-items:flex-start;justify-content:center;padding:12px;background:rgba(8,34,47,.85);touch-action:auto";
        var box = document.createElement("form");
        box.style.cssText = "background:#ebd999;color:#08222f;border:4px solid #0c1f28;padding:12px;font:600 17px sans-serif;display:flex;flex-wrap:wrap;gap:10px;align-items:center;width:min(640px,100%)";
        var label = document.createElement("label");
        label.textContent = UTF8ToString(labelPointer);
        label.style.cssText = "width:100%";
        var input = document.createElement(multiline ? "textarea" : "input");
        input.value = UTF8ToString(textPointer);
        if (max > 0) {
            input.maxLength = max;
        }
        input.id = "uaifoot-text";
        input.autocomplete = "off";
        input.enterKeyHint = multiline ? "enter" : "done";
        label.htmlFor = input.id;
        // 16 px or more: below it a phone zooms the page in
        input.style.cssText = "flex:1;min-width:180px;min-height:48px;font:600 20px sans-serif;padding:6px 10px;border:3px solid #b85e00;background:#fbf4d8;color:#08222f;user-select:text;-webkit-user-select:text";
        function button(words, colours) {
            var made = document.createElement("button");
            made.textContent = words;
            made.style.cssText = "min-height:48px;padding:6px 18px;font:600 18px sans-serif;border:3px solid #0c1f28;" + colours;
            return made;
        }
        function close(state) {
            Module.uaiFootAskText = input.value;
            Module.uaiFootAskState = state;
            input.blur();
            cover.remove();
            Module.uaiFootAsk = null;
        }
        var ok = button("OK", "background:#b85e00;color:#fbf4d8");
        ok.type = "submit";
        var cancel = button("Cancelar", "background:#fbf4d8;color:#08222f");
        cancel.type = "button";
        cancel.onclick = function () { close(2); };
        box.onsubmit = function (event) {
            event.preventDefault();
            close(1);
        };
        // the game listens to every key of the page and would swallow the letters
        ["keydown", "keyup", "keypress"].forEach(function (type) {
            cover.addEventListener(type, function (event) {
                event.stopPropagation();
                if (type === "keydown" && event.key === "Escape") {
                    close(2);
                }
            });
        });
        // a tap on the dark around the box would take the focus, and the keyboard with it
        ["touchend", "mousedown"].forEach(function (type) {
            cover.addEventListener(type, function (event) {
                if (event.target === cover) {
                    event.preventDefault();
                    input.focus();
                }
            }, { passive: false });
        });
        box.append(label, input, ok, cancel);
        cover.appendChild(box);
        document.body.appendChild(cover);
        Module.uaiFootAsk = cover;
        // Android raises the keyboard by itself here; an iPhone waits for a tap on the box
        input.focus();
        input.setSelectionRange(input.value.length, input.value.length);
    },

    // 0 still writing, 1 said OK, 2 gave up
    UaiFootAskState: function () {
        return Module.uaiFootAskState === undefined ? 2 : Module.uaiFootAskState;
    },

    UaiFootAskText: function () {
        var text = Module.uaiFootAskText || "";
        var size = lengthBytesUTF8(text) + 1;
        var pointer = _malloc(size);
        stringToUTF8(text, pointer, size);
        return pointer;
    },

    UaiFootAskText__deps: ["malloc"]
});
