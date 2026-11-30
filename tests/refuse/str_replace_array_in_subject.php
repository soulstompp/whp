<?php
echo "start\n";
var_dump(str_replace("a", "b", ["x" => "aa", "y" => ["no"]])); // refused here
echo "end\n";
