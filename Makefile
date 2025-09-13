run:
	@rm -rf /tmp/example/_site
	# @cargo run init /tmp/example
	@cp ~/projects/bewakes.github.io/posts/* /tmp/example/content/posts
	@cargo run build -s /tmp/example -o /tmp/example/_site

serve:
	@cargo run serve -s /tmp/example -o /tmp/example/_site
