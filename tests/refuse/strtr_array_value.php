<?php
echo "start\n";
var_dump(strtr("abc", ["a" => [1]])); // refused here
echo "end\n";
