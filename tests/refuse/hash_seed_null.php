<?php
echo "before\n";
echo hash("xxh64", "a", false, ["seed" => null]), "\n"; // refused here
