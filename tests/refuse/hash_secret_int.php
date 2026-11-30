<?php
echo "before\n";
echo hash("xxh3", "a", false, ["secret" => 12345]), "\n"; // refused here
