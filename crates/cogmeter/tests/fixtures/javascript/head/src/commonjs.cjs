// A CommonJS module: a function with no name of its own is named by its line.
const fs = require("node:fs");

function Queue(size) {
  this.size = size;
}

Queue.prototype.push = function (job) {
  if (this.jobs.length >= this.size) {
    throw new Error("full");
  }

  this.jobs.push(job);
};

exports.read = (path) => {
  try {
    return fs.readFileSync(path, "utf8");
  } catch (error) {
    return null;
  }
};

module.exports.Queue = Queue;

module.exports = function main(argv) {
  return argv.length > 2 ? run(argv[2]) : usage();
};

(function () {
  if (process.env.DEBUG) {
    trace();
  }
})();
