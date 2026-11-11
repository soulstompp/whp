<?php echo "a\n"; echo NAN, "\n"; echo (string) NAN, "\n"; echo "x" . NAN, "\n"; var_dump(strval(NAN)); var_dump(substr(NAN, 0)); var_dump(INF . "", -INF . ""); echo "b\n"; // refused here
