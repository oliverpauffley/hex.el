
(add-to-list 'load-path "/Users/ollie/code/rust/hex.el/target/debug/")
(unload-feature 'hexel)
(module-load (expand-file-name "target/debug/libhexel.dylib"))

(hexel-my-message-from-rust)
(my-sum 1 3)

(setq my-canvas
      (list 'image :type 'canvas :id 'canvas-test-2
            :data-width 500 :data-height 500
            :data (make-vector (* 320 240) #xFF000000)))
(insert (propertize "#" 'display hex-canvas))#
(hexel-update-pixel my-canvas)
