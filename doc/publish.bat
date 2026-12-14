@echo off
rem builds the site and copies it into ../docs (GitHub Pages)
dotnet build project.proj /t:MakeDoc;PublishDoc
