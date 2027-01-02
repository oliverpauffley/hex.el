
(add-to-list 'load-path "/Users/ollie/code/rust/hex.el/target/debug/")
(unload-feature 'hexel)
(module-load (expand-file-name "target/debug/libhexel.dylib"))


(setq my-canvas
      (list 'image :type 'canvas :id 'canvas-test-2
            :data-width 700 :data-height 700))

(insert (propertize "c" 'display my-canvas))c

(hexel-update-pixel my-canvas '(:grid_type "rectangle" :width 10 :height 10 :border 10 :labelled "true"))
(hexel-update-pixel my-canvas '(:grid_type "hexagon" :size 2 :border 50 :bg_color #x9990000 :labelled "false"))


(defun hexel-random-color ()
  "Return a random opaque ARGB color."
  (logior #xff000000 (random #x1000000)))

(defvar hex-color-timer nil)

(when (timerp hex-color-timer)
  (cancel-timer hex-color-timer))

(setq hex-color-timer
      (run-with-timer 0 2
                      (lambda ()
                        (hexel-update-pixel my-canvas (hexel-random-color)))))
