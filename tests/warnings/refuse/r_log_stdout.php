<?php
// error_log() type 3 to /dev/stdout, which PHP's streams open through the link it is.
echo "a\n";
var_dump(error_log("m3\n", 3, "/dev/stdout")); // refused here
