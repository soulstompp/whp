<?php
echo 1/3, "\n";
ini_restore("precision");
ini_set("precision", "14");
ini_set("precision", "17"); // refused here
echo 1/3, "\n";
