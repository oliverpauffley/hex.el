
(add-to-list 'load-path "/Users/ollie/code/rust/hex.el/target/debug/")
(unload-feature 'hexel)
(module-load (expand-file-name "target/debug/libhexel.dylib"))

(setq my-canvas
      (list 'image :type 'canvas :id 'canvas-test-2
            :data-width 500 :data-height 500
            :data (make-vector (* 320 240) #xFF000000)))


(insert (propertize "#" 'display my-canvas))



#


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
