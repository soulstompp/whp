<?php
echo "a\n";
[$GLOBALS["this"]] = [1]; // refused here
echo "b\n";
