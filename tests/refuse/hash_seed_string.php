<?php
echo hash("murmur3a", "a", false, ["seed" => 5]), "\n";
echo hash("murmur3a", "a", false, ["seed" => "5"]), "\n"; // refused here
