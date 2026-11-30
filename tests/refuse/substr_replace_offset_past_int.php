<?php
echo "start\n";
var_dump(substr_replace(["Hello"], "J", [1e30], [1])); // refused here
echo "end\n";
