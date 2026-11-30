<?php
echo "before\n";
echo strlen(password_hash("a", 1.5, ["cost" => 4])), "\n"; // refused here
