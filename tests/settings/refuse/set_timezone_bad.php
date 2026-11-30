<?php
echo "before\n";
ini_set("date.timezone", "Nowhere/X"); // refused here
echo ini_get("date.timezone"), "\n";
