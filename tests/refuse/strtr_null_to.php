<?php
echo "start\n";
var_dump(strtr("abc", "ab", null)); // refused here
echo "end\n";
