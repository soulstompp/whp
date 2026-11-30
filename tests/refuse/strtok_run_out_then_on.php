<?php
var_dump(strtok("a,,", ","));
var_dump(strtok(","));
var_dump(strtok(",")); // refused here
echo "end\n";
