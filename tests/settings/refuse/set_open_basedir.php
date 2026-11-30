<?php
echo "before\n";
ini_set("open_basedir", "inc"); // refused here
echo "after\n";
