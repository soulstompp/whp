<?php
echo "start\n";
var_dump(strtr("Hi all", ["" => "x", "a" => "y"])); // refused here
echo "end\n";
