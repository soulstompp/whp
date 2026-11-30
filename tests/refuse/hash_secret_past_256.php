<?php
echo strlen(str_repeat("s", 300)), "\n";
echo hash("xxh128", "a", false, ["secret" => str_repeat("s", 300)]), "\n"; // refused here
