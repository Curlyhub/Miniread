/** @type {import('tailwindcss').Config} */
module.exports = {
    content: ["*.html", "./src/**/*.rs",],
    theme: {
      extend: {},
      fontFamily: {
        'Roboto': ['"Roboto"', 'Arial'],
      },
    },
    plugins: [],
  }