# Licence texts

Full licence texts of the libraries Agent Switchyard is built from, as required
by their licences when the program is distributed as a binary. Each library's
own repository (listed in [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md))
is the authoritative source.

{{#each licenses}}
## {{name}}

Used by: {{#each used_by}}{{#if @index}}, {{/if}}`{{crate.name}} {{crate.version}}`{{/each}}

```
{{#each text}}
{{this}}
{{/each}}
```

{{/each}}
