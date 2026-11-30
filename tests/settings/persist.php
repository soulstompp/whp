<?php
// What a page sets is its own: every request of the page starts from the process's settings.
echo ini_get("date.timezone"), " ", ini_get("user_agent"), " ", error_reporting(), "\n";
ini_set("date.timezone", "Asia/Tokyo");
ini_set("user_agent", "whp");
error_reporting(E_ALL);
echo ini_get("date.timezone"), " ", ini_get("user_agent"), " ", ini_get("error_reporting"), "\n";
