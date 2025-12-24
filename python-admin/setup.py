from setuptools import setup, find_packages

setup(
    name="agent-admin",
    version="0.1.0",
    packages=find_packages(),
    install_requires=[
        "pydantic>=2.0.0",
        "typing-extensions>=4.8.0",
    ],
    entry_points={
        "console_scripts": [
            "agent-admin=admin.cli:main",
        ],
    },
    python_requires=">=3.8",
)

