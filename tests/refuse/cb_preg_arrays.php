<?php
echo preg_replace_callback('/a/', fn($m) => 'b', 'aaa'), "\n";
echo json_encode(preg_replace_callback('/a/', fn($m) => 'b', ['x' => 'aa', 'y' => 'ca'])), "\n"; // refused here
echo json_encode(preg_replace_callback(['/a/', '/b/'], fn($m) => 'c', 'ab')), "\n";
