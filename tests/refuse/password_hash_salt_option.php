<?php
echo "before\n";
echo strlen(password_hash("a", PASSWORD_BCRYPT, ["cost" => 4, "salt" => "0123456789012345678901"])), "\n"; // refused here
