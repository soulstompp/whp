<?php
echo "start\n";
var_dump(substr_replace(["H", [1]], "J", 0, 0)); // refused here
echo "end\n";
