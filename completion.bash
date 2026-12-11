# This is an example completion function for the cldl program.
# It has completion for subcommands on the first argument,
# and completion for todo titles on the 2nd argument if
# The first argument is one that requires a title,
# otherwise completes for files.
#
# The function requires Bash 5.3 or newer, since it uses compgen -V

_cldl() {
    local input=${COMP_WORDS[COMP_CWORD]}

    if ((COMP_CWORD == 1)); then
        # completion for subcommands if on the first argument
        local commands
        commands=$(cldl list-commands)
        compgen -V COMPREPLY -W "$commands" -- "$input"
    else
        # Completion for titles if it's appropriate (if we are on the 2nd
        # argument and the first argument is one that requires a title)
        if ((COMP_CWORD == 2)) &&
            [[ "${COMP_WORDS[1]}" == "done" ||
                "${COMP_WORDS[1]}" == "edit" ||
                "${COMP_WORDS[1]}" == "set" ||
                "${COMP_WORDS[1]}" == "rename" ||
                "${COMP_WORDS[1]}" == "rm" ||
                "${COMP_WORDS[1]}" == "remove" ]]; then
            local titles
            titles=$(cldl list-titles)
            compgen -V COMPREPLY -W "$titles" -- "$input"
        else
            # else complete for files
            compopt -o filenames
            compgen -V COMPREPLY -f -- "$input"
        fi
    fi
}
complete -F _cldl cldl
