/** @type {import('tailwindcss').Config} */
export default {
  content: ['./src/**/*.{html,js,svelte,ts}'],
  theme: {
    extend: {
      colors: {
        gcc: {
          bg: '#0a0a0f',
          card: '#14141f',
          'card-hover': '#1a1a2e',
          border: '#1e1e30',
          'border-active': '#00d4ff',
          accent: '#00d4ff',
          'accent-dim': '#0099bb',
          purple: '#a855f7',
          'purple-dim': '#7c3aed',
          green: '#22c55e',
          orange: '#f59e0b',
          red: '#ef4444',
          text: '#e2e8f0',
          'text-dim': '#94a3b8',
          'text-muted': '#64748b'
        }
      },
      fontFamily: {
        sans: ['Inter', 'system-ui', '-apple-system', 'sans-serif'],
        mono: ['JetBrains Mono', 'Fira Code', 'monospace']
      },
      boxShadow: {
        'gcc': '0 0 15px rgba(0, 212, 255, 0.1)',
        'gcc-active': '0 0 20px rgba(0, 212, 255, 0.3)',
        'gcc-purple': '0 0 15px rgba(168, 85, 247, 0.2)',
      },
      backgroundImage: {
        'gcc-gradient': 'linear-gradient(135deg, #0a0a0f 0%, #0f0f1a 100%)',
        'gcc-card': 'linear-gradient(145deg, #14141f 0%, #111122 100%)',
      },
      animation: {
        'glow-pulse': 'glow-pulse 2s ease-in-out infinite',
        'temp-gradient': 'temp-gradient 3s ease infinite',
      },
      keyframes: {
        'glow-pulse': {
          '0%, 100%': { boxShadow: '0 0 5px rgba(0, 212, 255, 0.2)' },
          '50%': { boxShadow: '0 0 20px rgba(0, 212, 255, 0.4)' }
        },
        'temp-gradient': {
          '0%, 100%': { backgroundPosition: '0% 50%' },
          '50%': { backgroundPosition: '100% 50%' }
        }
      }
    }
  },
  plugins: []
};
