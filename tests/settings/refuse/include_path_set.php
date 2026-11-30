<?php
echo get_include_path(), "\n";
set_include_path("/nope");
echo get_include_path(), "\n";
